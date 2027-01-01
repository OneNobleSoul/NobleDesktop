/** What the animal does on the screen. The overlay writes it, the drawing reads it. */
export interface BodyMotion {
  /** Total distance walked in px. Drives the legs, so paws do not slide. */
  walked: number;
  /** Turn of the body in degrees while it flies or dangles. */
  tilt: number;
  /** Flattened by a landing or before a jump, 0..0.3. */
  squash: number;
  /** Music is playing. */
  nod: boolean;
}
