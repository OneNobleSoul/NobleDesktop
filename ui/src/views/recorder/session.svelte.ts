// The course of one recording: choose, count down, record, save.
import { call } from '$lib/ipc';
import { addSound, openScreen, type Capture } from './capture';
import { bitrate, chooseFormat, Stopwatch } from './formats';
import { ChunkWriter, toBase64, TooSlowError } from './writer';

export type Phase = 'idle' | 'choosing' | 'countdown' | 'recording' | 'paused' | 'saving' | 'saved' | 'failed';
export type Problem = 'unsupported' | 'capture' | 'write' | 'slow';

export interface RecordOptions { fps: number; systemAudio: boolean; microphone: boolean }

const COUNTDOWN = 3;
/** Length of a chunk in ms. After a crash at most this much is missing. */
const SLICE = 1000;

export class RecorderSession {
  phase = $state<Phase>('idle');
  count = $state(COUNTDOWN);
  elapsed = $state(0);
  path = $state('');
  problem = $state<{ kind: Problem; detail: string } | null>(null);
  /** The microphone was wanted, but could not be used. */
  mute = $state(false);

  private capture: Capture | null = null;
  private recorder: MediaRecorder | null = null;
  private writer: ChunkWriter | null = null;
  private file = '';
  private watch = new Stopwatch();
  private ticker: ReturnType<typeof setInterval> | undefined;
  /** Changes with every start and cancel, so late answers of an old attempt are ignored. */
  private attempt = 0;

  async start(options: RecordOptions): Promise<void> {
    const own = ++this.attempt;
    this.problem = null;
    this.elapsed = 0;
    this.watch = new Stopwatch();
    const format = chooseFormat((type) => MediaRecorder.isTypeSupported(type));
    if (!format || !navigator.mediaDevices?.getDisplayMedia) return this.fail('unsupported');

    this.phase = 'choosing';
    let capture: Capture;
    try {
      const screen = await openScreen(options.fps, options.systemAudio);
      capture = await addSound(screen, options.microphone);
    } catch (e) {
      // Closing the selection is a decision, not an error.
      if (own !== this.attempt) return;
      if (e instanceof DOMException && ['NotAllowedError', 'AbortError'].includes(e.name)) this.phase = 'idle';
      else this.fail('capture', e);
      return;
    }
    if (own !== this.attempt) return capture.stop();
    this.capture = capture;
    this.mute = !capture.microphone;
    capture.picture.addEventListener('ended', () => own === this.attempt && this.shareEnded());

    if (!(await this.countDown(own))) return;
    try {
      const file = await call('rec_begin', { extension: format.extension });
      if (own !== this.attempt) return void (await call('rec_end', { id: file, discard: true }));
      this.file = file;
      this.record(capture, format.mimeType, options.fps);
    } catch (e) {
      if (own !== this.attempt) return;
      // With a file on the disk the encoder is the one that refused.
      const kind = this.file ? 'capture' : 'write';
      await this.close(true).catch((error: unknown) => console.error('rec_end', error));
      if (own === this.attempt) this.fail(kind, e);
    }
  }

  private async countDown(own: number): Promise<boolean> {
    this.phase = 'countdown';
    for (this.count = COUNTDOWN; this.count > 0; this.count--) {
      await new Promise((r) => setTimeout(r, 1000));
      if (own !== this.attempt) return false;
    }
    return true;
  }

  private record(capture: Capture, mimeType: string, fps: number): void {
    const { width = 1920, height = 1080, frameRate = fps } = capture.picture.getSettings();
    const id = this.file;
    this.writer = new ChunkWriter(
      async (chunk) => call('rec_chunk', { id, data: await toBase64(chunk) }),
      (e) => void this.abort(e instanceof TooSlowError ? 'slow' : 'write', e),
    );
    const recorder = new MediaRecorder(capture.stream, { mimeType, videoBitsPerSecond: bitrate(width, height, Math.min(fps, frameRate)), audioBitsPerSecond: 160_000 });
    recorder.ondataavailable = (e) => this.writer?.push(e.data);
    recorder.onerror = (e) => void this.abort('capture', e);
    this.recorder = recorder;
    recorder.start(SLICE);
    this.run(true);
  }

  private run(on: boolean): void {
    const now = performance.now();
    if (on) this.watch.start(now);
    else this.watch.pause(now);
    this.elapsed = this.watch.elapsed(now);
    clearInterval(this.ticker);
    if (on) this.ticker = setInterval(() => (this.elapsed = this.watch.elapsed(performance.now())), 250);
    this.phase = on ? 'recording' : 'paused';
  }

  togglePause(): void {
    if (this.phase === 'recording') this.recorder?.pause();
    else if (this.phase === 'paused') this.recorder?.resume();
    else return;
    this.run(this.phase === 'paused');
  }

  /** Ends the recording and keeps the file. */
  async stop(): Promise<void> {
    if (this.phase !== 'recording' && this.phase !== 'paused') return;
    this.phase = 'saving';
    try {
      const { path, lost } = await this.close(false);
      this.path = path;
      if (lost !== undefined) this.fail('write', lost);
      // Stopped before the first picture arrived.
      else if (!path) this.fail('capture');
      else this.phase = 'saved';
    } catch (e) {
      this.fail('write', e);
    }
  }

  /** Throws the recording away. Also cancels the countdown. */
  async discard(): Promise<void> {
    this.attempt++;
    this.phase = 'idle';
    await this.close(true).catch((e: unknown) => this.fail('write', e));
  }

  /** The user ended the share in the bar of the system. */
  private shareEnded(): void {
    if (this.phase === 'countdown') void this.discard();
    else void this.stop();
  }

  private async abort(kind: Problem, error: unknown): Promise<void> {
    // While saving, `stop` reports a lost chunk itself.
    if (this.phase !== 'recording' && this.phase !== 'paused') return;
    this.phase = 'saving';
    // What is on the disk already may still be useful.
    this.path = await this.close(false).then((r) => r.path, () => '');
    this.fail(kind, error);
  }

  private async close(discard: boolean): Promise<{ path: string; lost: unknown }> {
    clearInterval(this.ticker);
    // Taken out first, because a new recording may start before this one is written.
    const { recorder, writer, file, capture } = this;
    this.capture = null;
    this.recorder = null;
    this.writer = null;
    this.file = '';
    if (recorder && recorder.state !== 'inactive') {
      const stopped = new Promise((r) => (recorder.onstop = r));
      recorder.ondataavailable = (e) => writer?.push(e.data);
      recorder.stop();
      await stopped;
    }
    capture?.stop();
    const lost = await writer?.finish();
    // A file without content helps nobody.
    return { path: file ? await call('rec_end', { id: file, discard: discard || !writer?.written }) : '', lost };
  }

  private fail(kind: Problem, error?: unknown): void {
    this.capture?.stop();
    this.capture = null;
    this.problem = { kind, detail: error instanceof Error ? error.message : typeof error === 'string' ? error : '' };
    this.phase = 'failed';
  }

  reset(): void {
    this.phase = 'idle';
    this.path = '';
    this.problem = null;
  }

  destroy(): void {
    if (this.phase === 'recording' || this.phase === 'paused') void this.stop();
    else if (this.phase === 'countdown' || this.phase === 'choosing') void this.discard();
  }
}
