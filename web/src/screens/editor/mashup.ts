import { MashupLayout, type Mashup, type ScreenSummary } from "@afterimage/management-client";

/** Where each view of a layout sits, in the order the layout lists its views.
 * The renderer's table of places (`crates/render-typst/src/layouts.rs`) owns the
 * count and order; this copies them for the pickers' names, and the server
 * refuses a mashup with another count. */
export const PLACES: Record<MashupLayout, readonly string[]> = {
  "1Lx1R": ["Left", "Right"],
  "1Tx1B": ["Top", "Bottom"],
  "1Lx2R": ["Left", "Top right", "Bottom right"],
  "2Lx1R": ["Top left", "Bottom left", "Right"],
  "2Tx1B": ["Top left", "Top right", "Bottom"],
  "1Tx2B": ["Top", "Bottom left", "Bottom right"],
  "2x2": ["Top left", "Top right", "Bottom left", "Bottom right"],
};

/** What a layout is called in its picker. */
export const LAYOUT_NAMES: Record<MashupLayout, string> = {
  "1Lx1R": "Left and right",
  "1Tx1B": "Top and bottom",
  "1Lx2R": "Left, two on the right",
  "2Lx1R": "Two on the left, right",
  "2Tx1B": "Two at the top, bottom",
  "1Tx2B": "Top, two at the bottom",
  "2x2": "Four quarters",
};

const LAYOUTS = new Set<string>(Object.values(MashupLayout));

/** The mashup a document holds, once it reads as one. */
export function mashupOf(value: unknown): Mashup | undefined {
  if (!value || typeof value !== "object" || !("mashup" in value)) return undefined;
  const mashup = (value as { mashup: unknown }).mashup as Partial<Mashup> | null;
  if (!mashup || typeof mashup.layout !== "string" || !LAYOUTS.has(mashup.layout)) return undefined;
  return { layout: mashup.layout, views: Array.isArray(mashup.views) ? mashup.views : [] };
}

/** The mashup in `layout`, its views kept in order and as many as the layout has. */
export function relaid(mashup: Mashup, layout: MashupLayout): Mashup {
  const views = PLACES[layout].map((_, index) => mashup.views[index] ?? {});
  return { layout, views };
}

/** The mashup with view `index` showing `screen`, or left empty, and as many
 * views as its layout has. */
export function showing(mashup: Mashup, index: number, screen: number | undefined): Mashup {
  return {
    ...mashup,
    views: PLACES[mashup.layout].map((_, at) =>
      at === index ? (screen === undefined ? {} : { screen }) : (mashup.views[at] ?? {}),
    ),
  };
}

/** What a view's picker says for a screen it shows but no longer offers: the
 * mashup itself, a mashup, one not found, or its number while the screens load. */
export function unoffered(
  value: string,
  screens: readonly ScreenSummary[] | undefined,
  self: number | undefined,
): string {
  if (self !== undefined && value === String(self)) return "This mashup";
  if (screens === undefined) return `Screen ${value}`;
  const screen = screens.find((each) => String(each.id) === value);
  if (!screen) return `Screen ${value}, not found`;
  return screen.shows === undefined ? screen.name : `${screen.name}, a mashup`;
}

/** The screens a view can show: the account's that are not mashups, besides the
 * mashup itself. */
export function viewable(screens: readonly ScreenSummary[], self: number | undefined): ScreenSummary[] {
  return screens
    .filter((screen) => screen.shows === undefined && screen.id !== self)
    .sort((a, b) => a.name.localeCompare(b.name));
}
