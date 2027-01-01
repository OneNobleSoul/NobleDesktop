/** Beyond this the disk is slower than the recording. Stopping is better than running out of memory. */
const MAX_WAITING = 128 * 1024 * 1024;

export class TooSlowError extends Error {}

/** Writes chunks strictly one after another, so the file stays valid and nothing piles up in memory. */
export class ChunkWriter {
  private tail: Promise<void> = Promise.resolve();
  private waiting = 0;
  private failure: unknown;
  /** Chunks that are safely on the disk. */
  written = 0;

  constructor(
    private readonly write: (chunk: Blob) => Promise<void>,
    /** Called once, as soon as a chunk is lost. */
    private readonly onfail: (error: unknown) => void,
  ) {}

  push(chunk: Blob): void {
    if (chunk.size === 0 || this.failure !== undefined) return;
    if (this.waiting + chunk.size > MAX_WAITING) return this.fail(new TooSlowError());
    this.waiting += chunk.size;
    this.tail = this.tail.then(async () => {
      if (this.failure !== undefined) return;
      try {
        await this.write(chunk);
        this.written++;
      } catch (e) {
        this.fail(e);
      } finally {
        this.waiting -= chunk.size;
      }
    });
  }

  /** Resolves when everything is written, with the error if a chunk was lost. */
  async finish(): Promise<unknown> {
    await this.tail;
    return this.failure;
  }

  private fail(error: unknown): void {
    if (this.failure !== undefined) return;
    this.failure = error ?? new Error('write failed');
    this.onfail(this.failure);
  }
}

/** Content of a blob as base64, encoded by the browser in one go. */
export function toBase64(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const url = reader.result as string;
      resolve(url.slice(url.indexOf(',') + 1));
    };
    reader.onerror = () => reject(reader.error ?? new Error('FileReader'));
    reader.readAsDataURL(blob);
  });
}
