import { ChevronDown, ChevronRight, RotateCcw, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import type { Messages } from "../lib/i18n";
import fixture from "./sample.json";

const button =
  "inline-flex cursor-pointer items-center gap-2 rounded-[var(--radius-md)] border border-[var(--border-strong)] bg-[var(--bg-surface)] px-3 py-2 text-sm hover:bg-[var(--bg-surface-hover)]";

export function Sample({ t, close }: { t: Messages["sample"]; close: () => void }) {
  const [draft, setDraft] = useState(fixture.before);
  const [expanded, setExpanded] = useState(true);
  const title = useRef<HTMLHeadingElement>(null);
  const applied = draft === fixture.after;
  const canChange = applied || draft === fixture.before;
  const Chevron = expanded ? ChevronDown : ChevronRight;

  useEffect(() => {
    title.current?.focus();
  }, []);

  return (
    <main className="min-w-0 flex-1 overflow-auto p-6 text-sm sm:p-8">
      <section className="mx-auto flex max-w-2xl flex-col gap-5">
        <div className="flex items-center justify-between gap-3">
          <span className="flex items-center gap-2 text-[var(--text-secondary)]">
            <span aria-hidden="true" className="size-2 rounded-full bg-[var(--status-success)]" />
            {t.offline}
          </span>
          <button
            className={button}
            type="button"
            aria-label={t.close}
            title={t.close}
            onClick={close}
          >
            <X size={16} aria-hidden="true" />
          </button>
        </div>
        <div>
          <h1 ref={title} tabIndex={-1} className="mb-2 text-2xl font-semibold tracking-tight">
            {t.title}
          </h1>
          <p className="text-[var(--text-secondary)]">{t.privacy}</p>
        </div>
        <div className="flex flex-col gap-2 rounded-[var(--radius-md)] border border-[var(--border-subtle)] bg-[var(--bg-sidebar)] p-4">
          <h2 className="font-semibold">{t.request}</h2>
          <p className="text-[var(--text-secondary)]">{t.explanation}</p>
          <button
            type="button"
            className="flex cursor-pointer items-center gap-1 self-start py-2 font-semibold"
            aria-expanded={expanded}
            aria-controls="sample-diff"
            onClick={() => setExpanded(!expanded)}
          >
            <Chevron size={16} aria-hidden="true" /> {expanded ? t.hide : t.show}
          </button>
          <pre
            id="sample-diff"
            hidden={!expanded}
            className="overflow-auto rounded bg-[var(--bg-canvas)] p-3 leading-6"
          >
            <span className="text-[var(--signature)]">− {fixture.before}</span>
            {"\n"}
            <span className="text-[var(--status-success)]">+ {fixture.after}</span>
          </pre>
        </div>
        <div>
          <label className="font-semibold" htmlFor="sample-draft">
            {t.draft}
          </label>
          <textarea
            id="sample-draft"
            value={draft}
            onChange={(event) => setDraft(event.target.value)}
            spellCheck={false}
            autoComplete="off"
            rows={3}
            className="my-2 block w-full rounded-[var(--radius-md)] border border-[var(--border-strong)] bg-[var(--bg-surface)] p-3 font-mono"
          />
          <output htmlFor="sample-draft" className="text-[var(--text-secondary)]">
            {applied ? t.applied : canChange ? t.original : t.edited}
          </output>
        </div>
        <div className="flex flex-wrap gap-3">
          <button
            type="button"
            disabled={!canChange}
            className="cursor-pointer rounded-[var(--radius-md)] bg-[var(--accent)] px-4 py-2 font-semibold text-[var(--accent-foreground)] disabled:cursor-not-allowed disabled:opacity-50"
            onClick={() => setDraft(applied ? fixture.before : fixture.after)}
          >
            {applied ? t.remove : t.apply}
          </button>
          <button
            type="button"
            className={button}
            onClick={() => {
              setDraft(fixture.before);
              setExpanded(true);
            }}
          >
            <RotateCcw size={14} aria-hidden="true" />
            {t.reset}
          </button>
        </div>
      </section>
    </main>
  );
}
