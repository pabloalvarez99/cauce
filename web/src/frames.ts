// Precomputed frames: one byte per cell, each XORed with the frame before and gzipped.
// Water changes little between frames, so almost everything is zero.

export function deltaEncode(frames: Uint8Array[]): Uint8Array {
  const size = frames[0]?.length ?? 0;
  const out = new Uint8Array(size * frames.length);
  frames.forEach((frame, i) => {
    const previous = frames[i - 1];
    for (let k = 0; k < size; k++) out[i * size + k] = frame[k]! ^ (previous?.[k] ?? 0);
  });
  return out;
}

export function deltaDecode(bytes: Uint8Array, size: number): Uint8Array[] {
  if (bytes.length === 0 || bytes.length % size !== 0) throw new Error("frames have the wrong length");
  const frames: Uint8Array[] = [];
  for (let at = 0; at < bytes.length; at += size) {
    const frame = bytes.slice(at, at + size);
    const previous = frames.at(-1);
    if (previous) for (let k = 0; k < size; k++) frame[k]! ^= previous[k]!;
    frames.push(frame);
  }
  return frames;
}

export async function packAsync(frames: Uint8Array[]): Promise<Uint8Array> {
  return pipe(deltaEncode(frames), new CompressionStream("gzip"));
}

export async function unpackFrames(packed: Uint8Array, size: number): Promise<Uint8Array[]> {
  return deltaDecode(await pipe(packed, new DecompressionStream("gzip")), size);
}

async function pipe(bytes: Uint8Array, through: CompressionStream | DecompressionStream): Promise<Uint8Array> {
  const stream = new Blob([bytes as Uint8Array<ArrayBuffer>]).stream().pipeThrough(through);
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

/** Frames in a whole event, counting the first one. An unfinished run stores fewer. */
export const WHOLE = 145;

/** Undoes gzip, unless the server already did it on the way. */
export async function gunzipped(bytes: Uint8Array<ArrayBuffer>): Promise<Uint8Array<ArrayBuffer>> {
  if (bytes[0] !== 0x1f || bytes[1] !== 0x8b) return bytes;
  const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}
