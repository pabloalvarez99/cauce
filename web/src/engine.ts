/** What the page needs from a solver: run forward and read the depths. */
export interface Engine {
  advanceTo(t_s: number): void;
  depth(): Float32Array;
}
