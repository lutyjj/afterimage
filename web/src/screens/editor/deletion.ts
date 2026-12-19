import type { Device, Playlist, ScreenSummary } from "@afterimage/management-client";

const names = (things: ReadonlyArray<{ name: string }>) => things.map((thing) => thing.name).join(", ");

/** What deleting a screen does to the playlists that hold it, the displays that
 * pin it or sleep on it, and the mashups that show it, as the server's deletion
 * does it. Until the lists have loaded, it says what happens without naming
 * anyone. */
export function screenDeletion(
  screenId: number,
  playlists: readonly Playlist[] | undefined,
  devices: readonly Device[] | undefined,
  screens: readonly ScreenSummary[] | undefined,
): string {
  if (playlists === undefined || devices === undefined || screens === undefined) {
    return "It leaves every playlist that holds it, which may leave one with no screens; displays pinned on it go back to their schedules, those that sleep on it sleep on Afterimage's own sleep screen instead, and its views in mashups are left empty.";
  }
  const holding = playlists.filter((playlist) => playlist.screens.includes(screenId));
  const emptied = holding.filter((playlist) => playlist.screens.every((id) => id === screenId));
  const kept = holding.filter((playlist) => !emptied.includes(playlist));
  const pinned = devices.filter((device) => device.shows.screenId === screenId);
  const sleeping = devices.filter((device) => device.sleep.screenId === screenId);
  const mashups = screens.filter((screen) => screen.shows?.includes(screenId));
  // A mashup may show it in more than one view.
  const views = screens.flatMap((screen) => screen.shows ?? []).filter((id) => id === screenId).length;
  const parts = [
    kept.length > 0 &&
      `It leaves ${kept.length === 1 ? "the playlist" : "the playlists"} ${names(kept)}, whose displays move on to their other screens.`,
    emptied.length > 0 &&
      `${names(emptied)} ${emptied.length === 1 ? "is" : "are"} left with no screens, so ${emptied.length === 1 ? "its" : "their"} displays show “Nothing to show”.`,
    pinned.length > 0 &&
      `${names(pinned)} ${pinned.length === 1 ? "goes" : "go"} back to ${pinned.length === 1 ? "its" : "their"} schedule.`,
    sleeping.length > 0 &&
      `${names(sleeping)} ${sleeping.length === 1 ? "sleeps" : "sleep"} on Afterimage's own sleep screen instead.`,
    mashups.length > 0 &&
      `${views === 1 ? "Its view" : "Its views"} in ${names(mashups)} ${views === 1 ? "is" : "are"} left empty.`,
  ].filter(Boolean);
  return parts.length > 0 ? parts.join(" ") : "No playlist, display or mashup uses it.";
}
