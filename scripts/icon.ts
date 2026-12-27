/**
 * Draws the logo and makes the icon of the app and the picture in the installer from it. Run it with `bun run icon` after a change.
 *
 * @remarks
 * The logo is a page with a folded corner. Two lines cut it into an S. Windows shows it in many
 * sizes, and each one is drawn on its own with edges on whole pixels, so small icons stay sharp.
 *
 * @packageDocumentation
 */
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { toBitmap } from "./bitmap";

/** The logo at one size, in pixels. */
interface Drawing {
  /** The width and height of the whole picture. */
  readonly size: number;
  /** How thick the S is. */
  readonly stroke: number;
  /** How wide the lines are that cut the page. */
  readonly line: number;
  /** The width of the page. */
  readonly width: number;
  /** The radius of the corners. */
  readonly radius: number;
}

const PAGE = "#17808f";
const FOLD = "#8fd3dc";
/** The side of the window in light mode, `--side` in `tokens.css`. */
const SIDE = "#f1f5f6";
const ROOT = resolve(import.meta.dirname, "..");

/** The logo for everything that isn't an icon of Windows. */
const LOGO: Drawing = { size: 48, stroke: 10, line: 5, width: 32, radius: 2 };

/** The icon in each size that Windows asks for, from 16 pixels to 256, also on screens with scaling. */
const ICONS: readonly Drawing[] = [
  { size: 16, stroke: 3, line: 2, width: 10, radius: 0.5 },
  { size: 20, stroke: 4, line: 2, width: 12, radius: 1 },
  { size: 24, stroke: 5, line: 3, width: 15, radius: 1 },
  { size: 32, stroke: 7, line: 3, width: 20, radius: 1 },
  { size: 40, stroke: 9, line: 4, width: 27, radius: 2 },
  LOGO,
  { size: 64, stroke: 14, line: 7, width: 44, radius: 3 },
  { size: 256, stroke: 54, line: 27, width: 172, radius: 11 },
];

/** The picture beside the first and the last page of the installer, in the size that Windows shows without scaling. */
const SIDEBAR = { width: 164, height: 314 };
/** How much larger the picture is in the file, so it stays sharp on screens with scaling. */
const SIDEBAR_SCALE = 2;

/**
 * Draws the shapes of the logo.
 *
 * @param drawing - The logo at one size.
 * @returns The shapes as SVG.
 */
function shapes({ size, stroke, line, width, radius: r }: Drawing): string {
  const left = Math.floor((size - width) / 2);
  const top = Math.floor((size - 3 * stroke - 2 * line) / 2);
  const right = left + width;
  // The upper and lower edges of both lines, and the lower edge of the page
  const [a, b, c, d, bottom] = [stroke, line, stroke, line, stroke].map(
    (_, index, heights) => top + heights.slice(0, index + 1).reduce((sum, height) => sum + height),
  ) as [number, number, number, number, number];
  const fold = right - stroke;
  const page = [
    `M${left + r} ${top}H${fold}V${a - r}a${r} ${r} 0 0 0 ${r} ${r}H${left + stroke}V${b}H${right - r}a${r} ${r} 0 0 1 ${r} ${r}`,
    `V${bottom - r}a${r} ${r} 0 0 1-${r} ${r}H${left + r}a${r} ${r} 0 0 1-${r}-${r}V${d}H${fold}V${c}`,
    `H${left + r}a${r} ${r} 0 0 1-${r}-${r}V${top + r}a${r} ${r} 0 0 1 ${r}-${r}Z`,
  ].join("");
  const corner = `M${fold} ${top}L${right} ${a}H${fold + r}a${r} ${r} 0 0 1-${r}-${r}Z`;
  return `  <path fill="${PAGE}" d="${page}" />
  <path fill="${FOLD}" d="${corner}" />
`;
}

/**
 * Puts shapes into a square picture.
 *
 * @param size - The width and height of the picture.
 * @param content - The shapes as SVG.
 * @returns The picture as SVG.
 */
function picture(size: number, content: string): string {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${size} ${size}">\n${content}</svg>\n`;
}

/**
 * Draws the picture in the installer, with the logo in its middle.
 *
 * @returns The picture as SVG. It is square, as Tauri only takes such pictures, and only its left part counts.
 */
function drawSidebar(): string {
  const { width, height } = SIDEBAR;
  const scale = 2;
  const [x, y] = [width, height].map((length) => (length - scale * LOGO.size) / 2);
  const logo = `<g transform="translate(${x} ${y}) scale(${scale})">\n${shapes(LOGO)}</g>\n`;
  return picture(height, `<rect width="${height}" height="${height}" fill="${SIDE}" />\n${logo}`);
}

/**
 * Turns a square picture into a PNG file.
 *
 * @param svg - The picture.
 * @param pixels - The width and height of the file.
 * @returns The content of the file.
 */
function render(svg: string, pixels: number): Buffer {
  const folder = mkdtempSync(join(tmpdir(), "share-check-icon-"));
  const source = join(folder, "icon.svg");
  writeFileSync(source, svg);
  const tauri = resolve(ROOT, "node_modules/@tauri-apps/cli/tauri.js");
  const size = pixels.toString();
  // Its warnings are about fonts of this computer, which the logo doesn't use. A failure still throws
  execFileSync(process.execPath, [tauri, "icon", source, "--output", folder, "--png", size], {
    cwd: ROOT,
    stdio: "pipe",
  });
  return readFileSync(join(folder, `${size}x${size}.png`));
}

/**
 * Puts pictures into one icon file of Windows.
 *
 * @param pictures - The size and the PNG file of each picture.
 * @returns The content of the icon file.
 */
function pack(pictures: readonly { readonly size: number; readonly png: Buffer }[]): Buffer {
  const header = Buffer.alloc(6 + 16 * pictures.length);
  // The kind of the file, 1 for icons, and the number of pictures
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(pictures.length, 4);
  let offset = header.length;
  for (const [index, { size, png }] of pictures.entries()) {
    const entry = 6 + 16 * index;
    // The size has one byte, in which 0 stands for 256
    header.writeUInt8(size % 256, entry);
    header.writeUInt8(size % 256, entry + 1);
    // One plane with 32 bits per pixel
    header.writeUInt16LE(1, entry + 4);
    header.writeUInt16LE(32, entry + 6);
    header.writeUInt32LE(png.length, entry + 8);
    header.writeUInt32LE(offset, entry + 12);
    offset += png.length;
  }
  return Buffer.concat([header, ...pictures.map(({ png }) => png)]);
}

writeFileSync(resolve(ROOT, "assets/logo.svg"), picture(LOGO.size, shapes(LOGO)));
const icon = pack(
  ICONS.map((drawing) => ({ size: drawing.size, png: render(picture(drawing.size, shapes(drawing)), drawing.size) })),
);
writeFileSync(resolve(ROOT, "src-tauri/icons/icon.ico"), icon);
const height = SIDEBAR.height * SIDEBAR_SCALE;
const sidebar = toBitmap(render(drawSidebar(), height), height, SIDEBAR.width * SIDEBAR_SCALE);
writeFileSync(resolve(ROOT, "src-tauri/installer/sidebar.bmp"), sidebar);
console.log("Drew assets/logo.svg, src-tauri/icons/icon.ico and src-tauri/installer/sidebar.bmp");
