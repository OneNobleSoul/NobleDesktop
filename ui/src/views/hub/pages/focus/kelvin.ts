/** Colour of white light at a temperature, 0..1 per channel. Approximation by Tanner Helland. */
export function kelvinToRgb(kelvin: number): [number, number, number] {
  const k = Math.min(40000, Math.max(1000, kelvin)) / 100;
  const unit = (v: number) => Math.min(1, Math.max(0, v / 255));
  const red = k <= 66 ? 255 : 329.698727446 * (k - 60) ** -0.1332047592;
  const green = k <= 66 ? 99.4708025861 * Math.log(k) - 161.1195681661 : 288.1221695283 * (k - 60) ** -0.0755148492;
  const blue = k >= 66 ? 255 : k <= 19 ? 0 : 138.5177312231 * Math.log(k - 10) - 305.0447927307;
  return [unit(red), unit(green), unit(blue)];
}
