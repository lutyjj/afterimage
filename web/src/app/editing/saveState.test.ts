import { describe, expect, it } from "vitest";

import { saveState } from "./saveState";

describe("an editor's save state", () => {
  it("is saved for a screen opened and left as it was", () => {
    expect(saveState({ saving: false, stored: true, dirty: false })).toBe("saved");
  });

  it("is unsaved once the screen is changed", () => {
    expect(saveState({ saving: false, stored: true, dirty: true })).toBe("unsaved");
  });

  it("is new for a screen the server does not hold, changed or not", () => {
    for (const dirty of [false, true]) {
      expect(saveState({ saving: false, stored: false, dirty })).toBe("new");
    }
  });

  it("is saving while a save runs, whatever came before", () => {
    for (const stored of [false, true]) {
      expect(saveState({ saving: true, stored, dirty: true })).toBe("saving");
    }
  });
});
