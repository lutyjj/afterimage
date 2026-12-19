import type { Display, Screen, ScreenDocument, ViewSize } from "@afterimage/management-client";
import { useMutation, useQuery } from "@tanstack/react-query";
import {
  buttonClass,
  CellSelect,
  classes,
  ConfirmDialog,
  Content,
  EmptyState,
  Field,
  IconButton,
  Notice,
  OptionCards,
  SegmentedControl,
  Select,
  TitleField,
  TopBar,
  useNarrow,
  useToast,
  useUnsavedChanges,
  WIDE_COLUMN_CLASS,
} from "linen";
import { Grid3x3, Trash2 } from "lucide-react";
import { useMemo, useRef, useState, useSyncExternalStore, type CSSProperties } from "react";
import { Link, useLocation, useNavigate, useParams } from "react-router";

import { client, displayModelsQuery, messageOf, queryClient, serverQuery } from "../../app/client";
import { ACT_SECONDS, within } from "../../app/deadline";
import { SaveButton } from "../../app/editing/SaveButton";
import { saveState } from "../../app/editing/saveState";
import { useSaveShortcut } from "../../app/editing/useSaveShortcut";
import { devicesQuery } from "../../devices/queries";
import { Panel } from "../../panel/Panel";
import { playlistsQuery } from "../../playlists/queries";
import { screenQuery, screensQuery } from "../queries";
import { Editor, type EditorHandle, type Located } from "./Editor";
import { mashupOf, viewable } from "./mashup";
import { MashupPanel } from "./MashupPanel";
import { sourcesNamed } from "./sourceProblems";
import { SourcesPanel } from "./SourcesPanel";
import { screenDeletion } from "./deletion";
import { STARTERS } from "./starters";
import { usePreview } from "./usePreview";
import { openingText, parseYaml, rangeOf, withMashup } from "./yamlDocument";

const TRAIL = [{ href: "/screens", label: "Screens" }];

/** The views a screen is previewed in: the whole display, or a mashup's view of
 * that size, drawn where a mashup of views that size puts its first. */
const SIZES: Array<{ value: ViewSize; label: string }> = [
  { value: "full", label: "Full" },
  { value: "halfVertical", label: "Half width" },
  { value: "halfHorizontal", label: "Half height" },
  { value: "quadrant", label: "Quarter" },
];

/** Where the YAML and the preview stand side by side, Tailwind's `lg`, which
 * is where the preview column scrolls on its own. */
const SIDE_BY_SIDE = "(width >= 64rem)";

function watchSideBySide(listener: () => void) {
  const media = window.matchMedia(SIDE_BY_SIDE);
  media.addEventListener("change", listener);
  return () => media.removeEventListener("change", listener);
}

function useSideBySide() {
  return useSyncExternalStore(watchSideBySide, () => window.matchMedia(SIDE_BY_SIDE).matches);
}

/** Writing a screen: its YAML beside a preview the server draws at the display's
 * own pixels, with what each source answered and every problem in place. */
export function ScreenEditor() {
  const { screenId } = useParams();
  const id = screenId === undefined ? undefined : Number(screenId);
  const screen = useQuery({ ...screenQuery(id ?? 0), enabled: id !== undefined });

  if (id !== undefined && screen.isPending) return <TopBar trail={TRAIL} title="Screen" wide />;
  if (id !== undefined && screen.isError) {
    return (
      <>
        <TopBar trail={TRAIL} title="Screen" wide />
        <Content>
          <EmptyState title="This screen could not load" description={messageOf(screen.error)}>
            <Link to="/screens" className={buttonClass()}>
              Back to screens
            </Link>
          </EmptyState>
        </Content>
      </>
    );
  }
  return <Workbench key={id ?? "new"} screen={screen.data} />;
}

function Workbench({ screen }: { screen: Screen | undefined }) {
  const navigate = useNavigate();
  // A screen just created keeps the text it was written as.
  const written = (useLocation().state as { text?: string } | null)?.text;
  const editor = useRef<EditorHandle>(null);
  const starter = STARTERS[0];
  const initialText = screen ? openingText(screen.document, written) : (starter?.yaml ?? "");
  const [text, setText] = useState(initialText);
  const [name, setName] = useState(screen?.name ?? starter?.name ?? "");
  const [baseline, setBaseline] = useState({ text: screen ? initialText : "", name: screen?.name ?? "" });
  const [touched, setTouched] = useState(Boolean(screen));
  const [grid, setGrid] = useState(false);
  const [size, setSize] = useState<ViewSize>("full");
  const sideBySide = useSideBySide();
  const narrow = useNarrow();
  const starterId = STARTERS.find((candidate) => candidate.yaml === text)?.id;
  const start = (id: string) => {
    const candidate = STARTERS.find((each) => each.id === id);
    if (!candidate) return;
    editor.current?.setText(candidate.yaml);
    setName(candidate.name);
  };

  const parsed = useMemo(() => parseYaml(text), [text]);
  const mashup = useMemo(() => mashupOf(parsed.value), [parsed.value]);
  const screens = useQuery(screensQuery).data;
  const devices = useQuery(devicesQuery).data;
  const models = useQuery(displayModelsQuery).data;
  const server = useQuery(serverQuery).data;
  const secretNames = server?.secretNames ?? [];

  const [target, setTarget] = useState<string>();
  const [display, setDisplay] = useState<Display>();
  const firstDevice = devices?.[0];
  const chosenTarget = target ?? (firstDevice ? `device:${firstDevice.id}` : "model");
  const chosenDevice = chosenTarget.startsWith("device:")
    ? devices?.find((device) => `device:${device.id}` === chosenTarget)
    : undefined;
  // Without a device, the server's default display.
  const chosenDisplay: Display | undefined = chosenDevice?.display ?? display ?? server?.defaultDisplay;
  const model = models?.find((candidate) => candidate.name === chosenDisplay?.model);
  const palette = model?.palettes.find((candidate) => candidate.id === chosenDisplay?.palette);

  // A mashup fills the display.
  const preview = usePreview(parsed.value, chosenDisplay, chosenDevice?.id, mashup ? undefined : size, screen?.id);

  const located: Array<Located & { path?: string | undefined }> = useMemo(
    () =>
      preview.problems.map((problem) => {
        const range = problem.path ? rangeOf(parsed.document, problem.path) : undefined;
        return { from: range?.[0] ?? 0, to: range?.[1] ?? 0, message: problem.message, path: problem.path };
      }),
    [preview.problems, parsed.document],
  );
  const inText = useMemo(() => located.filter((problem) => problem.to > problem.from), [located]);
  const named = useMemo(() => sourcesNamed(preview.problems), [preview.problems]);

  const valid = parsed.value !== undefined && name.trim().length > 0;

  const save = useMutation({
    mutationFn: async () => {
      const document = parsed.value as ScreenDocument;
      return screen
        ? (await client.updateScreen({ screenId: screen.id, name: name.trim(), document })).screen
        : (await client.createScreen({ name: name.trim(), document })).screen;
    },
    onSuccess: async (saved) => {
      setBaseline({ text, name: saved.name });
      queryClient.setQueryData(screenQuery(saved.id).queryKey, saved);
      await queryClient.invalidateQueries({ queryKey: screensQuery.queryKey });
      if (!screen) void navigate(`/screens/${saved.id}`, { replace: true, state: { text } });
    },
  });

  // A new screen holding an untouched starter has nothing to lose.
  const dirty = screen || save.isSuccess ? text !== baseline.text || name.trim() !== baseline.name : touched;

  // A new screen can be saved as it stands, starter and all.
  const canSave = valid && !save.isPending && (dirty || (!screen && !save.isSuccess));

  const toast = useToast();
  const [confirmDelete, setConfirmDelete] = useState(false);
  const remove = useMutation({
    mutationFn: () => within(ACT_SECONDS, (options) => client.deleteScreen({ screenId: screen?.id ?? 0 }, options)),
    onSuccess: () => {
      setBaseline({ text, name: name.trim() });
      // The screen is gone, so its own query is dropped rather than asked again,
      // and so are those of the mashups whose views it emptied, which the next
      // visit reads afresh.
      if (screen) {
        queryClient.removeQueries({ queryKey: screenQuery(screen.id).queryKey });
        for (const mashup of screens ?? []) {
          if (mashup.shows?.includes(screen.id))
            queryClient.removeQueries({ queryKey: screenQuery(mashup.id).queryKey });
        }
      }
      // The dialog waits on the delete alone; the lists refresh behind it.
      void queryClient.invalidateQueries({ queryKey: screensQuery.queryKey });
      void queryClient.invalidateQueries({ queryKey: playlistsQuery.queryKey });
      void queryClient.invalidateQueries({ queryKey: devicesQuery.queryKey });
      toast.show({ text: `${screen?.name ?? "The screen"} deleted` });
      void navigate("/screens");
    },
    onError: (error) => toast.show({ text: `The screen was not deleted. ${messageOf(error)}`, sticky: true }),
  });
  const playlists = useQuery(playlistsQuery).data;

  useSaveShortcut(() => {
    if (canSave) save.mutate();
  });
  useUnsavedChanges(dirty, { name: "this screen", pending: save.isPending || remove.isPending });

  return (
    <div
      className="flex flex-col lg:h-dvh"
      style={model ? ({ "--display-width": `${model.width}px` } as CSSProperties) : undefined}
    >
      <TopBar
        trail={TRAIL}
        wide
        title={
          <TitleField
            aria-label="Screen name"
            value={name}
            maxLength={64}
            required
            placeholder="Name this screen"
            onChange={(event) => setName(event.target.value)}
          />
        }
      >
        {screen && (
          <IconButton
            variant="destructive"
            aria-label="Delete screen"
            title="Delete screen"
            disabled={remove.isPending}
            onClick={() => setConfirmDelete(true)}
          >
            <Trash2 aria-hidden="true" className="size-4" />
          </IconButton>
        )}
        <SaveButton
          state={saveState({ saving: save.isPending, stored: screen !== undefined || save.isSuccess, dirty })}
          disabled={!canSave}
          onSave={() => save.mutate()}
        />
      </TopBar>

      <div className={classes(WIDE_COLUMN_CLASS, "flex min-h-0 flex-1 flex-col gap-4 py-3")}>
        {save.isError && <Notice tone="danger" title={messageOf(save.error)} />}

        {!screen && !touched && (
          // On a phone a picker one control tall, so the YAML starts on the
          // first screen; wider, a card for each with what it shows.
          <div>
            {narrow ? (
              <Select
                label="Start from an example"
                choices={STARTERS.map((candidate) => ({ value: candidate.id, label: candidate.name }))}
                value={starterId ?? ""}
                onValueChange={start}
              />
            ) : (
              <Field label="Start from an example">
                <OptionCards
                  label="Start from an example"
                  // Six examples stand in even rows: three a row, six on a wide desk.
                  className="md:grid-cols-3 2xl:grid-cols-6"
                  options={STARTERS.map((candidate) => ({
                    value: candidate.id,
                    label: candidate.name,
                    description: candidate.summary,
                  }))}
                  value={starterId}
                  onValueChange={start}
                />
              </Field>
            )}
          </div>
        )}

        <div className="grid min-h-0 flex-1 gap-4 lg:grid-cols-[minmax(24rem,1fr)_minmax(0,calc(var(--display-width,50%)+0.5rem))]">
          <div className="min-h-0 min-w-0 max-lg:h-[60dvh]">
            <Editor
              ref={editor}
              initial={initialText}
              label="Screen document, YAML"
              problems={inText}
              onChange={(next) => {
                setText(next);
                if (!touched && !STARTERS.some((candidate) => candidate.yaml === next)) setTouched(true);
              }}
            />
          </div>

          <aside
            aria-label="Preview"
            data-scroll-box={sideBySide ? "" : undefined}
            className="grid min-h-0 min-w-0 content-start gap-4 max-lg:w-[min(100%,var(--display-width,100%))] max-lg:justify-self-center lg:overflow-y-auto lg:pr-2"
          >
            <div className="flex flex-wrap items-center gap-2">
              <span className="text-sm text-text-secondary">Preview on</span>
              <CellSelect
                aria-label="Preview on"
                className="max-w-64"
                choices={[
                  ...(devices ?? []).map((device) => ({ value: `device:${device.id}`, label: device.name })),
                  { value: "model", label: "A display model" },
                ]}
                value={chosenTarget}
                onValueChange={setTarget}
              />
              {chosenTarget === "model" && (
                <>
                  <CellSelect
                    aria-label="Display model"
                    className="max-w-64"
                    choices={[...(models ?? [])]
                      .sort((a, b) => a.label.localeCompare(b.label))
                      .map((candidate) => ({ value: candidate.name, label: candidate.label }))}
                    value={chosenDisplay?.model ?? ""}
                    onValueChange={(value) => {
                      const next = models?.find((candidate) => candidate.name === value);
                      const first = next?.palettes[0];
                      if (next && first) setDisplay({ model: next.name, palette: first.id });
                    }}
                  />
                  <CellSelect
                    aria-label="Colors"
                    className="max-w-64"
                    choices={(model?.palettes ?? []).map((candidate) => ({
                      value: candidate.id,
                      label: candidate.name,
                    }))}
                    value={chosenDisplay?.palette ?? ""}
                    onValueChange={(value) =>
                      chosenDisplay && setDisplay({ model: chosenDisplay.model, palette: value })
                    }
                  />
                </>
              )}
              <IconButton
                aria-label="Layout grid"
                aria-pressed={grid}
                title="Layout grid"
                className={classes(
                  grid && "border-accent bg-accent-weak text-accent hover:border-accent hover:bg-accent-weak",
                )}
                onClick={() => setGrid((on) => !on)}
              >
                <Grid3x3 aria-hidden="true" className="size-4" />
              </IconButton>
              {!mashup && <SegmentedControl label="View size" options={SIZES} value={size} onValueChange={setSize} />}
              <span aria-live="polite" className="text-sm text-text-muted">
                {preview.drawing
                  ? "Drawing"
                  : preview.stale && preview.image
                    ? "The last preview that drew; see the problems below"
                    : ""}
              </span>
            </div>

            <Panel
              src={preview.image}
              alt="The screen as the display will show it"
              width={model?.width}
              height={model?.height}
              colors={palette?.colors}
              paletteName={palette?.name}
              empty={parsed.value === undefined ? "Fix the YAML to draw" : "Drawing"}
              busy={preview.drawing}
              overlay={grid && model ? <LayoutGrid width={model.width} height={model.height} /> : undefined}
            />

            {(preview.failure || parsed.errors.length > 0 || located.length > 0) && (
              <section aria-labelledby="problems-title" className="grid gap-2">
                <h3 id="problems-title" className="text-sm font-medium text-danger">
                  Problems
                </h3>
                <ul className="overflow-hidden rounded-button border border-[color-mix(in_oklab,var(--color-danger)_30%,var(--color-border))] bg-surface text-sm">
                  {parsed.errors.map((error, index) => (
                    <li key={`yaml-${index}`} className="border-t border-border first:border-t-0">
                      <button
                        type="button"
                        className="w-full cursor-pointer px-3 py-2 text-left hover:bg-danger/6"
                        onClick={() => editor.current?.select(error.from, error.to)}
                      >
                        <Where>YAML</Where> {error.message}
                      </button>
                    </li>
                  ))}
                  {preview.failure && (
                    <li className="border-t border-border px-3 py-2 text-danger first:border-t-0">{preview.failure}</li>
                  )}
                  {located.map((problem, index) => (
                    <li key={index} className="border-t border-border first:border-t-0">
                      <button
                        type="button"
                        disabled={problem.to <= problem.from}
                        className="w-full cursor-pointer px-3 py-2 text-left enabled:hover:bg-danger/6 disabled:cursor-default"
                        onClick={() => editor.current?.select(problem.from, problem.to)}
                      >
                        {problem.path && <Where>{problem.path}</Where>} {problem.message}
                      </button>
                    </li>
                  ))}
                </ul>
              </section>
            )}

            {mashup ? (
              <MashupPanel
                mashup={mashup}
                screens={viewable(screens ?? [], screen?.id)}
                named={screens}
                self={screen?.id}
                onChange={(next) => editor.current?.setText(withMashup(text, next))}
              />
            ) : (
              <SourcesPanel sources={preview.sources} named={named} secretNames={secretNames} />
            )}
          </aside>
        </div>
      </div>

      {screen && (
        <ConfirmDialog
          open={confirmDelete}
          onOpenChange={setConfirmDelete}
          title={`Delete ${screen.name}?`}
          description={screenDeletion(screen.id, playlists, devices, screens)}
          confirmLabel="Delete screen"
          destructive
          onConfirm={() => remove.mutateAsync().then(() => setConfirmDelete(false))}
        />
      )}
    </div>
  );
}

/** Where in the document a problem arose. */
function Where({ children }: { children: string }) {
  return <span className="mr-1 font-mono text-xs text-danger">{children}</span>;
}

/** Guides over the preview: every 40 device pixels, stronger every 200, and the
 * centre lines. */
function LayoutGrid({ width, height }: { width: number; height: number }) {
  const cell = (step: number, size: number) => `${(step / size) * 100}%`;
  return (
    <div
      aria-hidden="true"
      className="layout-grid pointer-events-none absolute inset-0"
      style={{
        backgroundSize: `${cell(40, width)} ${cell(40, height)}, ${cell(40, width)} ${cell(40, height)}, ${cell(200, width)} ${cell(200, height)}, ${cell(200, width)} ${cell(200, height)}`,
      }}
    >
      <span data-axis="x" className="layout-centre absolute inset-y-0 left-1/2 w-px" />
      <span data-axis="y" className="layout-centre absolute inset-x-0 top-1/2 h-px" />
    </div>
  );
}
