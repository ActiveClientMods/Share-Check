/**
 * Turns PNG files into bitmaps, the only kind of picture that the installer can show.
 *
 * @packageDocumentation
 */
import { inflateSync } from "node:zlib";

/** The bytes per pixel in a PNG file from Tauri: red, green, blue and how opaque it is. */
const PNG_PIXEL = 4;
/** The bytes per pixel in a bitmap: blue, green and red. */
const BITMAP_PIXEL = 3;
/** The length of everything before the pixels of a bitmap. */
const BITMAP_HEADER = 54;

/**
 * Reads the pixels of a PNG file with eight bits per colour, as Tauri writes it.
 *
 * @param png - The content of the file.
 * @param size - Its width and height.
 * @returns Four bytes for each pixel, row by row from the top.
 * @throws When the file has another size or kind of pixels.
 */
function readPixels(png: Buffer, size: number): Buffer {
  const parts: Buffer[] = [];
  // The file starts with 8 bytes that name its kind. Each part has its length, name, content and checksum
  for (let at = 8; at < png.length; at += png.readUInt32BE(at) + 12) {
    if (png.toString("latin1", at + 4, at + 8) === "IDAT")
      parts.push(png.subarray(at + 8, at + 8 + png.readUInt32BE(at)));
  }
  const data = inflateSync(Buffer.concat(parts));
  const width = size * PNG_PIXEL;
  if (data.length !== size * (width + 1)) throw new Error("The PNG file has another size or kind of pixels.");
  const pixels = Buffer.alloc(size * width);
  for (let index = 0; index < pixels.length; index++) {
    const row = Math.floor(index / width);
    const isFirst = index % width < PNG_PIXEL;
    const left = isFirst ? 0 : (pixels[index - PNG_PIXEL] ?? 0);
    const above = pixels[index - width] ?? 0;
    const corner = isFirst ? 0 : (pixels[index - width - PNG_PIXEL] ?? 0);
    // Each row starts with a byte that says from which neighbours its values are counted
    const guesses = [0, left, above, (left + above) >> 1, nearest(left, above, corner)];
    pixels[index] = (data[index + row + 1] ?? 0) + (guesses[data[row * (width + 1)] ?? 0] ?? 0);
  }
  return pixels;
}

/**
 * Guesses a value from its neighbours, as the PNG format describes it.
 *
 * @param left - The value to the left.
 * @param above - The value above.
 * @param corner - The value above on the left.
 * @returns The neighbour that is nearest to `left + above - corner`.
 */
function nearest(left: number, above: number, corner: number): number {
  const [toLeft, toAbove, toCorner] = [above - corner, left - corner, left + above - 2 * corner].map(Math.abs) as [
    number,
    number,
    number,
  ];
  if (toLeft <= toAbove && toLeft <= toCorner) return left;
  return toAbove <= toCorner ? above : corner;
}

/**
 * Makes a bitmap from the left part of a square PNG file without transparent parts.
 *
 * @param png - The content of the PNG file.
 * @param size - Its width and height.
 * @param width - How much of its width to keep.
 * @returns The content of the bitmap file.
 * @throws When the PNG file has another size or kind of pixels.
 */
export function toBitmap(png: Buffer, size: number, width: number): Buffer {
  const pixels = readPixels(png, size);
  // Rows end on a multiple of four bytes
  const rowLength = Math.ceil((width * BITMAP_PIXEL) / 4) * 4;
  const bitmap = Buffer.alloc(BITMAP_HEADER + rowLength * size);
  bitmap.write("BM", "latin1");
  bitmap.writeUInt32LE(bitmap.length, 2);
  bitmap.writeUInt32LE(BITMAP_HEADER, 10);
  // The length of the second half of the header
  bitmap.writeUInt32LE(40, 14);
  bitmap.writeInt32LE(width, 18);
  bitmap.writeInt32LE(size, 22);
  bitmap.writeUInt16LE(1, 26);
  bitmap.writeUInt16LE(8 * BITMAP_PIXEL, 28);
  for (let y = 0; y < size; y++) {
    // The lowest row comes first
    const target = BITMAP_HEADER + (size - 1 - y) * rowLength;
    for (let x = 0; x < width; x++) {
      const [red = 0, green = 0, blue = 0] = pixels.subarray((y * size + x) * PNG_PIXEL);
      bitmap.set([blue, green, red], target + x * BITMAP_PIXEL);
    }
  }
  return bitmap;
}
