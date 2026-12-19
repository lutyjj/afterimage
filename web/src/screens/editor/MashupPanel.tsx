import type { Mashup, MashupLayout, ScreenSummary } from "@afterimage/management-client";
import { Select } from "linen";

import { LAYOUT_NAMES, PLACES, relaid, showing } from "./mashup";

/** A mashup's layout and the screen each of its views shows, written back to
 * the YAML through `onChange`. */
export function MashupPanel({
  mashup,
  screens,
  named,
  onChange,
}: {
  mashup: Mashup;
  /** The screens a view can show. */
  screens: readonly ScreenSummary[];
  /** Every screen, to name one a view shows but cannot be given again. */
  named: readonly ScreenSummary[];
  onChange: (next: Mashup) => void;
}) {
  const choices = screens.map((screen) => ({ value: String(screen.id), label: screen.name }));
  const offered = new Set(choices.map((choice) => choice.value));
  // A screen a view shows that the list no longer offers: one made a mashup
  // since, or one deleted.
  const unavailable = (value: string) => {
    const screen = named.find((each) => String(each.id) === value);
    return {
      value,
      label: screen ? `${screen.name}, a mashup now` : `Screen ${value}, deleted`,
      disabled: true,
    };
  };
  return (
    <section className="grid min-w-0 gap-3" aria-labelledby="views-title">
      <h3 id="views-title" className="text-sm font-medium">
        Views
      </h3>
      <p className="text-sm text-text-secondary">
        Each view draws its screen from that screen's own data, with what the screen has for the view's size, under its
        own title bar.
      </p>
      <Select
        label="Layout"
        choices={(Object.keys(PLACES) as MashupLayout[]).map((layout) => ({
          value: layout,
          label: LAYOUT_NAMES[layout],
        }))}
        value={mashup.layout}
        onValueChange={(layout) => onChange(relaid(mashup, layout as MashupLayout))}
      />
      {PLACES[mashup.layout].map((place, index) => {
        const screen = mashup.views[index]?.screen;
        const value = screen === undefined ? "" : String(screen);
        return (
          <Select
            key={place}
            label={place}
            placeholder="Empty"
            choices={value === "" || offered.has(value) ? choices : [...choices, unavailable(value)]}
            value={value}
            onValueChange={(next) => onChange(showing(mashup, index, next === "" ? undefined : Number(next)))}
          />
        );
      })}
    </section>
  );
}
