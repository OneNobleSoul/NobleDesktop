// Picture and sound of a recording.

/** Options of Chromium that the DOM types do not know yet. */
interface DisplayOptions extends DisplayMediaStreamOptions {
  systemAudio?: 'include' | 'exclude';
  surfaceSwitching?: 'include' | 'exclude';
}

export interface Capture {
  stream: MediaStream;
  picture: MediaStreamTrack;
  /** False when the microphone was wanted, but is missing or not allowed. */
  microphone: boolean;
  stop: () => void;
}

export async function openScreen(fps: number, systemAudio: boolean): Promise<MediaStream> {
  const options: DisplayOptions = {
    video: { frameRate: { ideal: fps, max: fps } },
    // Voice filters would ruin music.
    audio: systemAudio ? { echoCancellation: false, noiseSuppression: false, autoGainControl: false } : false,
    systemAudio: systemAudio ? 'include' : 'exclude',
    surfaceSwitching: 'include',
  };
  return navigator.mediaDevices.getDisplayMedia(options);
}

/** Adds the microphone and mixes everything into one track, because a file has only one. */
export async function addSound(screen: MediaStream, wantsMicrophone: boolean): Promise<Capture> {
  const picture = screen.getVideoTracks()[0]!;
  const voice = wantsMicrophone ? await navigator.mediaDevices.getUserMedia({ audio: true }).catch(() => null) : null;
  const sources = [screen, voice].filter((s): s is MediaStream => !!s && s.getAudioTracks().length > 0);

  let context: AudioContext | undefined;
  let sound = sources[0]?.getAudioTracks() ?? [];
  if (sources.length > 1) {
    context = new AudioContext();
    const mix = context.createMediaStreamDestination();
    for (const source of sources) context.createMediaStreamSource(source).connect(mix);
    sound = mix.stream.getAudioTracks();
  }
  return {
    stream: new MediaStream([picture, ...sound]),
    picture,
    microphone: !wantsMicrophone || voice !== null,
    stop: () => {
      for (const source of [screen, voice]) source?.getTracks().forEach((t) => t.stop());
      void context?.close();
    },
  };
}
