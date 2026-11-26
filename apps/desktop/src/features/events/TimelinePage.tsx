import { useEffect, useMemo, useState } from "react";
import { PulseIcon } from "../../components/icons";
import {
  Badge,
  Button,
  Card,
  DefinitionList,
  Drawer,
  EmptyState,
  ErrorState,
  KeyValue,
  LoadingBlock,
  PageHeader,
  Pagination,
  SearchInput,
  SelectField,
} from "../../components/ui";
import { useI18n } from "../../i18n";
import { errorMessage } from "../../lib/api";
import { formatDateTime, humanKind, levelKey, shorten } from "../../lib/format";
import { useDebouncedValue, usePagedState, usePoll } from "../../lib/hooks";
import type { EventRecord, Paged } from "../../lib/types";

const channels = [
  "System",
  "Application",
  "Security",
  "Microsoft-Windows-Windows Defender/Operational",
  "Microsoft-Windows-PowerShell/Operational",
  "Microsoft-Windows-WMI-Activity/Operational",
  "Microsoft-Windows-TaskScheduler/Operational",
  "Microsoft-Windows-Sysmon/Operational",
];

const ranges = [
  { value: "", key: "timeline.allTime", ms: 0 },
  { value: "1h", key: "timeline.lastHour", ms: 3_600_000 },
  { value: "24h", key: "timeline.last24h", ms: 86_400_000 },
  { value: "7d", key: "timeline.last7d", ms: 604_800_000 },
] as const;

export function TimelinePage() {
  const { t, lang } = useI18n();
  const [search, setSearch] = useState("");
  const [kind, setKind] = useState("");
  const [channel, setChannel] = useState("");
  const [level, setLevel] = useState("");
  const [range, setRange] = useState("");
  const { limit, offset, setOffset, changeLimit } = usePagedState();
  const [selected, setSelected] = useState<EventRecord | null>(null);
  const debounced = useDebouncedValue(search);

  const since = useMemo(() => {
    const selectedRange = ranges.find((entry) => entry.value === range);
    return selectedRange && selectedRange.ms > 0
      ? new Date(Date.now() - selectedRange.ms).toISOString()
      : undefined;
  }, [range]);

  useEffect(() => {
    void debounced;
    void kind;
    void channel;
    void level;
    void range;
    setOffset(0);
  }, [debounced, kind, channel, level, range, setOffset]);

  const events = usePoll<Paged<EventRecord>>(
    "list_events",
    {
      filter: {
        search: debounced || undefined,
        kind: kind || undefined,
        channel: channel || undefined,
        level: level || undefined,
        since,
        limit,
        offset,
      },
    },
    8_000,
  );
  const kinds = usePoll<Array<[string, number]>>("list_event_kinds", undefined, 30_000);
  const items = events.data?.items ?? [];

  return (
    <div className="space-y-5">
      <PageHeader
        eyebrow={t("nav.monitor")}
        title={t("timeline.title")}
        description={t("timeline.subtitle")}
        actions={
          <Button variant="secondary" icon={<PulseIcon size={15} />} onClick={events.refresh}>
            {t("common.refresh")}
          </Button>
        }
      />

      <Card padded={false}>
        <div className="flex flex-wrap items-center gap-2 px-4 py-3">
          <SearchInput
            value={search}
            onChange={setSearch}
            placeholder={t("timeline.searchPlaceholder")}
            className="min-w-56 flex-1"
          />
          <SelectField
            label={t("timeline.kind")}
            value={kind}
            onChange={setKind}
            options={[
              { value: "", label: t("timeline.allKinds") },
              ...(kinds.data ?? []).map(([value, count]) => ({
                value,
                label: `${humanKind(value)} (${count})`,
              })),
            ]}
          />
          <SelectField
            label={t("timeline.channel")}
            value={channel}
            onChange={setChannel}
            options={[
              { value: "", label: t("timeline.allChannels") },
              ...channels.map((value) => ({ value, label: value })),
            ]}
          />
          <SelectField
            label={t("timeline.level")}
            value={level}
            onChange={setLevel}
            options={[
              { value: "", label: t("timeline.allLevels") },
              ...["critical", "error", "warning", "information", "verbose"].map((value) => ({
                value,
                label: t(levelKey(value)),
              })),
            ]}
          />
          <SelectField
            label={t("timeline.time")}
            value={range}
            onChange={setRange}
            options={ranges.map((entry) => ({ value: entry.value, label: t(entry.key) }))}
          />
        </div>
        {events.error ? (
          <div className="px-4 pb-3">
            <ErrorState message={errorMessage(events.error)} onRetry={events.refresh} compact />
          </div>
        ) : null}
        <div className="overflow-x-auto">
          <table className="data-table">
            <thead>
              <tr>
                <th>{t("timeline.time")}</th>
                <th>{t("timeline.level")}</th>
                <th>{t("timeline.kind")}</th>
                <th>{t("timeline.summary")}</th>
                <th>{t("timeline.channel")}</th>
              </tr>
            </thead>
            <tbody>
              {items.map((event) => (
                <tr
                  key={event.eventKey}
                  className="row-link"
                  tabIndex={0}
                  onClick={() => setSelected(event)}
                  onKeyDown={(keyboardEvent) => {
                    if (keyboardEvent.key === "Enter" || keyboardEvent.key === " ") {
                      keyboardEvent.preventDefault();
                      setSelected(event);
                    }
                  }}
                >
                  <td className="whitespace-nowrap text-[0.7rem] text-muted">
                    {formatDateTime(event.timestamp, lang)}
                  </td>
                  <td>
                    <Badge
                      tone={
                        event.level === "critical" || event.level === "error"
                          ? "danger"
                          : event.level === "warning"
                            ? "warn"
                            : "neutral"
                      }
                    >
                      {t(levelKey(event.level))}
                    </Badge>
                  </td>
                  <td className="max-w-48 truncate text-xs text-muted" title={event.kind}>
                    {humanKind(event.kind)}
                  </td>
                  <td className="max-w-[38rem] text-xs text-ink">{event.summary}</td>
                  <td className="max-w-56 truncate text-[0.68rem] text-muted" title={event.channel}>
                    {event.channel}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {!items.length && !events.loading ? (
          <EmptyState title={t("overview.noEvents")} icon={<PulseIcon size={20} />} />
        ) : null}
        {events.loading && !events.data ? (
          <div className="p-4">
            <LoadingBlock rows={6} />
          </div>
        ) : null}
        <Pagination
          total={events.data?.total ?? 0}
          limit={limit}
          offset={events.data?.offset ?? 0}
          onChange={setOffset}
          onPageSizeChange={changeLimit}
        />
      </Card>

      <p className="px-1 text-[0.7rem] leading-5 text-muted">{t("timeline.redactionNote")}</p>

      <Drawer
        open={Boolean(selected)}
        onClose={() => setSelected(null)}
        title={selected ? humanKind(selected.kind) : t("timeline.eventDetail")}
        subtitle={selected ? formatDateTime(selected.timestamp, lang) : undefined}
        wide
      >
        {selected ? (
          <div className="space-y-5">
            <div className="flex flex-wrap gap-2">
              <Badge tone="neutral">{selected.channel}</Badge>
              <Badge tone="neutral">{selected.provider}</Badge>
              <Badge tone="neutral">ID {selected.eventId}</Badge>
              <Badge tone="neutral">{t(levelKey(selected.level))}</Badge>
            </div>
            <p className="text-sm leading-6 text-ink">{selected.summary}</p>
            <DefinitionList
              items={[
                ["Event key", selected.eventKey],
                [t("timeline.provider"), selected.provider],
                ["PID", selected.processId ?? "—"],
                ["Process GUID", selected.processGuid ?? "—"],
                ["Image", shorten(selected.imagePath, 120)],
                ["User", selected.user ?? "—"],
                [
                  "Remote",
                  selected.remoteAddress ? `${selected.remoteAddress}:${selected.remotePort}` : "—",
                ],
                ["Account", selected.account ?? "—"],
                ["Entity", selected.entityKey ?? "—"],
                [t("timeline.confidenceNote"), selected.confidenceNote ?? "—"],
              ]}
            />
            <div>
              <p className="mb-2 text-xs font-semibold text-ink">{t("timeline.fields")}</p>
              {Object.keys(selected.fields).length ? (
                <div className="overflow-hidden rounded-xl border border-line">
                  <table className="data-table">
                    <tbody>
                      {Object.entries(selected.fields).map(([key, value]) => (
                        <tr key={key}>
                          <th className="w-48 !normal-case !tracking-normal">{key}</th>
                          <td>
                            <KeyValue value={value} />
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              ) : (
                <p className="text-xs text-muted">—</p>
              )}
            </div>
          </div>
        ) : null}
      </Drawer>
    </div>
  );
}
