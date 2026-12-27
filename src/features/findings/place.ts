import type { Place } from "../../backend/generated/Place";
import { m } from "../../paraglide/messages";
import { insideLabel, REQUEST_PARTS, TEXT_PARTS } from "./labels";

/** More about a place, on a line of its own. */
export interface PlaceDetail {
  /** What it says. */
  readonly text: string;
  /** How it is shown when there is little room: cut off, or with a break anywhere. */
  readonly kind?: "excerpt" | "address";
}

/** Where a finding is, in words. */
export interface PlaceWords {
  /** The place itself, such as a line. */
  readonly main: string;
  /** What helps to find it. */
  readonly details: readonly PlaceDetail[];
}

/** What is needed to say where a finding is. */
export interface PlaceContext {
  /** What is said about something that belongs to the document as a whole. */
  readonly documentLabel: string;
  /** The text that was found. The start of its paragraph is left out when it is the same. */
  readonly text: string;
}

/**
 * Says where something is.
 *
 * @param place - The place.
 * @param context - What is known about the finding.
 * @returns A few words.
 */
export function describePlace(place: Place, context: PlaceContext): PlaceWords {
  switch (place.kind) {
    case "inside": {
      const { main, details } = describePlace(place.place, context);
      return { main, details: [...details, { text: insideLabel(place), kind: "address" }] };
    }
    case "page":
      return { main: m.placePage({ page: place.page }), details: [] };
    case "paragraph": {
      const { heading, excerpt } = place;
      return {
        main: TEXT_PARTS[place.part]({ number: place.number }),
        details: [
          ...(heading ? [{ text: m.placeBelow({ heading }) }] : []),
          ...(excerpt && excerpt !== context.text ? [{ text: excerpt, kind: "excerpt" as const }] : []),
        ],
      };
    }
    case "sheet":
      return { main: m.placeSheet({ name: place.name }), details: place.cells ? [{ text: place.cells }] : [] };
    case "slide":
      return {
        main: m.placeSlide({ number: place.number }),
        details: [
          ...(place.title ? [{ text: m.slideTitle({ title: place.title }) }] : []),
          ...(place.object ? [{ text: place.object }] : []),
        ],
      };
    case "line":
      return { main: m.placeLine({ line: place.line }), details: [{ text: m.placeColumn({ column: place.column }) }] };
    case "request":
      return {
        main: m.placeRequest({ number: place.number, part: REQUEST_PARTS[place.part]() }),
        details: [{ text: `${place.method} ${place.address}`, kind: "address" }],
      };
    default:
      return { main: context.documentLabel, details: [] };
  }
}
