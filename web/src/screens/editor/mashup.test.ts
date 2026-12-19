import { MashupLayout, type ScreenSummary } from "@afterimage/management-client";
import { describe, expect, it } from "vitest";

import { LAYOUT_NAMES, mashupOf, PLACES, relaid, showing, unoffered, viewable } from "./mashup";

describe("a mashup", () => {
  it("names a place for every view of every layout the model has", () => {
    expect(Object.keys(PLACES).sort()).toEqual(Object.values(MashupLayout).sort());
    expect(Object.keys(LAYOUT_NAMES).sort()).toEqual(Object.values(MashupLayout).sort());
    expect(PLACES["2Lx1R"]).toEqual(["Top left", "Bottom left", "Right"]);
  });

  it("reads only a document whose mashup names a layout", () => {
    expect(mashupOf({ mashup: { layout: "2x2", views: [{ screen: 3 }] } })).toEqual({
      layout: "2x2",
      views: [{ screen: 3 }],
    });
    expect(mashupOf({ mashup: { layout: "3x3", views: [] } })).toBeUndefined();
    expect(mashupOf({ content: { title: { text: "A" } } })).toBeUndefined();
    expect(mashupOf(undefined)).toBeUndefined();
  });

  it("keeps its views in order when the layout changes, as many as the layout has", () => {
    const two = { layout: MashupLayout.LEFT_RIGHT, views: [{ screen: 3 }, { screen: 4 }] };
    expect(relaid(two, MashupLayout.QUARTERS).views).toEqual([{ screen: 3 }, { screen: 4 }, {}, {}]);
    expect(relaid(relaid(two, MashupLayout.QUARTERS), MashupLayout.TOP_BOTTOM).views).toEqual([
      { screen: 3 },
      { screen: 4 },
    ]);
  });

  it("shows a screen in one view, or leaves it empty", () => {
    const two = { layout: MashupLayout.LEFT_RIGHT, views: [{ screen: 3 }, {}] };
    expect(showing(two, 1, 5).views).toEqual([{ screen: 3 }, { screen: 5 }]);
    expect(showing(two, 0, undefined).views).toEqual([{}, {}]);
    // The YAML may list fewer views than the layout has.
    const short = { layout: MashupLayout.QUARTERS, views: [{ screen: 1 }, {}] };
    expect(showing(short, 2, 5).views).toEqual([{ screen: 1 }, {}, { screen: 5 }, {}]);
  });

  it("names a screen a view shows but no longer offers by what it is", () => {
    const screens: ScreenSummary[] = [
      { id: 1, name: "Weather", updatedAt: new Date(0) },
      { id: 2, name: "Both", shows: [1], updatedAt: new Date(0) },
    ];
    expect(unoffered("2", screens, 7)).toBe("Both, a mashup");
    expect(unoffered("7", screens, 7)).toBe("This mashup");
    expect(unoffered("9", screens, 7)).toBe("Screen 9, not found");
    expect(unoffered("abc", screens, 7), "as the YAML wrote it").toBe("Screen abc, not found");
    expect(unoffered("1", undefined, 7), "while the screens load").toBe("Screen 1");
  });

  it("offers the screens that are not mashups, but not itself", () => {
    const screen = (id: number, name: string, shows?: number[]): ScreenSummary => ({
      id,
      name,
      shows,
      updatedAt: new Date(0),
    });
    const screens = [screen(1, "Weather"), screen(2, "Both", [1]), screen(3, "Calendar"), screen(4, "Self")];
    expect(viewable(screens, 4).map((each) => each.name)).toEqual(["Calendar", "Weather"]);
  });
});
