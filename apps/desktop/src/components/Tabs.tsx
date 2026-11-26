import { useRef } from "react";

import { classNames } from "../lib/format";

export interface TabItem {
  id: string;
  label: string;
  icon?: React.ReactNode;
}

/**
 * Accessible tab strip with roving tabindex and ArrowLeft/ArrowRight/Home/End.
 * The page owns the hash route; this component only reports the requested id.
 */
export function Tabs({
  tabs,
  active,
  onChange,
  ariaLabel,
  panelIdPrefix,
  className,
}: {
  tabs: TabItem[];
  active: string;
  onChange: (id: string) => void;
  ariaLabel: string;
  panelIdPrefix?: string;
  className?: string;
}) {
  const refs = useRef<Record<string, HTMLButtonElement | null>>({});

  const move = (index: number) => {
    const next = tabs[index];
    if (!next) {
      return;
    }
    onChange(next.id);
    refs.current[next.id]?.focus();
  };

  const onKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    const current = tabs.findIndex((tab) => tab.id === active);
    if (current < 0) {
      return;
    }
    if (event.key === "ArrowRight") {
      event.preventDefault();
      move((current + 1) % tabs.length);
    } else if (event.key === "ArrowLeft") {
      event.preventDefault();
      move((current - 1 + tabs.length) % tabs.length);
    } else if (event.key === "Home") {
      event.preventDefault();
      move(0);
    } else if (event.key === "End") {
      event.preventDefault();
      move(tabs.length - 1);
    }
  };

  return (
    <div
      role="tablist"
      aria-label={ariaLabel}
      onKeyDown={onKeyDown}
      className={classNames(
        "flex gap-1 overflow-x-auto rounded-2xl border border-line bg-surface p-1 shadow-panel",
        className,
      )}
    >
      {tabs.map((tab) => {
        const selected = tab.id === active;
        return (
          <button
            key={tab.id}
            ref={(node) => {
              refs.current[tab.id] = node;
            }}
            type="button"
            role="tab"
            aria-selected={selected}
            aria-controls={panelIdPrefix ? `${panelIdPrefix}-panel-${tab.id}` : undefined}
            tabIndex={selected ? 0 : -1}
            onClick={() => onChange(tab.id)}
            className={classNames(
              "inline-flex shrink-0 items-center gap-2 whitespace-nowrap rounded-xl px-3 py-2 text-[0.72rem] font-semibold transition-colors focus:outline-none focus:ring-2 focus:ring-accent/30",
              selected
                ? "bg-accent text-on-accent shadow-sm"
                : "text-muted hover:bg-canvas hover:text-ink",
            )}
          >
            {tab.icon}
            {tab.label}
          </button>
        );
      })}
    </div>
  );
}
