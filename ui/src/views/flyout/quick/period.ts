const minutes = (time: string): number => {
  const [h = 0, m = 0] = time.split(':').map(Number);
  return h * 60 + m;
};

/** True between two times like `21:00`, also across midnight. */
export function inPeriod(now: Date, from: string, to: string): boolean {
  const [at, start, end] = [now.getHours() * 60 + now.getMinutes(), minutes(from), minutes(to)];
  return start <= end ? at >= start && at < end : at >= start || at < end;
}
