/**
 * Works out the contrast of two colours that are written in OKLCH.
 *
 * @packageDocumentation
 */

/** A colour as its lightness from 0 to 1, its chroma and its hue in degrees. */
export type Oklch = readonly [lightness: number, chroma: number, hue: number];

/**
 * Returns how bright a colour is, as WCAG defines it.
 *
 * @param color - The colour.
 * @returns A number from 0 for black to 1 for white.
 */
function luminance([lightness, chroma, hue]: Oklch): number {
  const angle = (hue * Math.PI) / 180;
  const a = chroma * Math.cos(angle);
  const b = chroma * Math.sin(angle);
  // The steps from OKLab to linear sRGB, from https://bottosson.github.io/posts/oklab
  const l = (lightness + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m = (lightness - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s = (lightness - 0.0894841775 * a - 1.291485548 * b) ** 3;
  const linear = [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ];
  const [red = 0, green = 0, blue = 0] = linear.map((part) => Math.min(1, Math.max(0, part)));
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}

/**
 * Returns the contrast of two colours, as WCAG defines it.
 *
 * @param first - One colour.
 * @param second - The other colour.
 * @returns A number from 1 for the same brightness to 21 for black and white.
 */
export function contrast(first: Oklch, second: Oklch): number {
  const [dark = 0, bright = 0] = [luminance(first), luminance(second)].sort((a, b) => a - b);
  return (bright + 0.05) / (dark + 0.05);
}
