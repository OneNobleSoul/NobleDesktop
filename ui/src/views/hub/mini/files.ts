import { call } from '$lib/ipc';

const urls = new Map<string, Promise<string>>();

/** URL a webview can load for a local file. Every path is asked for once. */
export function fileUrl(path: string): Promise<string> {
  let url = urls.get(path);
  if (!url) {
    url = call('file_url', { path });
    url.catch(() => urls.delete(path));
    urls.set(path, url);
  }
  return url;
}
