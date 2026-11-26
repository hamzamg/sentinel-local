import { useEffect, useState } from "react";
import { PowerIcon } from "../../components/icons";
import {
  Badge,
  Button,
  Card,
  DefinitionList,
  Drawer,
  EmptyState,
  ErrorState,
  LoadingBlock,
  NewBadge,
  PageHeader,
  Pagination,
  SearchInput,
  SignatureBadge,
} from "../../components/ui";
import { useI18n } from "../../i18n";
import { errorMessage } from "../../lib/api";
import { formatDateTime, shorten } from "../../lib/format";
import { useDebouncedValue, usePagedState, usePoll } from "../../lib/hooks";
import type { Paged, StartupEntry } from "../../lib/types";

export function StartupPage() {
  const { t, lang } = useI18n();
  const [search, setSearch] = useState("");
  const [includeAbsent, setIncludeAbsent] = useState(false);
  const { limit, offset, setOffset, changeLimit } = usePagedState();
  const [selected, setSelected] = useState<StartupEntry | null>(null);
  const debounced = useDebouncedValue(search);

  useEffect(() => {
    void debounced;
    void includeAbsent;
    setOffset(0);
  }, [debounced, includeAbsent, setOffset]);

  const startup = usePoll<Paged<StartupEntry>>(
    "list_startup",
    { search: debounced || undefined, includeAbsent, limitCount: limit, offsetCount: offset },
    30_000,
  );
  const items = startup.data?.items ?? [];

  return (
    <div className="space-y-5">
      <PageHeader
        eyebrow={t("nav.monitor")}
        title={t("startup.title")}
        description={t("startup.subtitle")}
        actions={
          <Button variant="secondary" icon={<PowerIcon size={15} />} onClick={startup.refresh}>
            {t("common.refresh")}
          </Button>
        }
      />
      <Card padded={false}>
        <div className="flex flex-wrap items-center gap-2 px-4 py-3">
          <SearchInput
            value={search}
            onChange={setSearch}
            placeholder={t("startup.searchPlaceholder")}
            className="min-w-56 flex-1"
          />
          <Button
            size="sm"
            variant={includeAbsent ? "primary" : "secondary"}
            onClick={() => setIncludeAbsent((value) => !value)}
            aria-pressed={includeAbsent}
          >
            {t("services.includeAbsent")}
          </Button>
        </div>
        {startup.error ? (
          <div className="px-4 pb-3">
            <ErrorState message={errorMessage(startup.error)} onRetry={startup.refresh} compact />
          </div>
        ) : null}
        <div className="overflow-x-auto">
          <table className="data-table">
            <thead>
              <tr>
                <th>{t("startup.name")}</th>
                <th>{t("startup.source")}</th>
                <th>{t("startup.location")}</th>
                <th>{t("startup.target")}</th>
                <th>{t("startup.signature")}</th>
                <th>{t("services.firstSeen")}</th>
              </tr>
            </thead>
            <tbody>
              {items.map((entry) => (
                <tr
                  key={entry.entryKey}
                  className="row-link"
                  tabIndex={0}
                  onClick={() => setSelected(entry)}
                  onKeyDown={(event) => {
                    if (event.key === "Enter" || event.key === " ") {
                      event.preventDefault();
                      setSelected(entry);
                    }
                  }}
                >
                  <td>
                    <div className="flex items-center gap-2">
                      <span className="font-medium text-ink">{entry.name}</span>
                      {entry.isNew ? <NewBadge /> : null}
                    </div>
                  </td>
                  <td>
                    <Badge tone="neutral">{entry.source}</Badge>
                  </td>
                  <td className="max-w-56 truncate text-xs text-muted" title={entry.location}>
                    {shorten(entry.location, 52)}
                  </td>
                  <td className="max-w-80 text-xs text-muted" title={entry.targetPath ?? ""}>
                    {shorten(entry.targetPath, 62)}
                  </td>
                  <td>
                    <SignatureBadge status={entry.signature.status} />
                  </td>
                  <td className="whitespace-nowrap text-[0.7rem] text-muted">
                    {formatDateTime(entry.firstSeen, lang)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {!items.length && !startup.loading ? (
          <EmptyState title={t("common.noData")} icon={<PowerIcon size={20} />} />
        ) : null}
        {startup.loading && !startup.data ? (
          <div className="p-4">
            <LoadingBlock />
          </div>
        ) : null}
        <Pagination
          total={startup.data?.total ?? 0}
          limit={limit}
          offset={startup.data?.offset ?? 0}
          onChange={setOffset}
          onPageSizeChange={changeLimit}
        />
      </Card>
      <p className="px-1 text-[0.7rem] leading-5 text-muted">{t("startup.shortcutNote")}</p>

      <Drawer
        open={Boolean(selected)}
        onClose={() => setSelected(null)}
        title={selected?.name ?? t("startup.name")}
        subtitle={selected?.source}
      >
        {selected ? (
          <div className="space-y-5">
            <div className="flex flex-wrap gap-2">
              <Badge tone="neutral">{selected.source}</Badge>
              <SignatureBadge status={selected.signature.status} />
              {selected.isNew ? <NewBadge /> : null}
            </div>
            <DefinitionList
              items={[
                [t("startup.location"), selected.location],
                [t("startup.target"), shorten(selected.targetPath, 140)],
                [t("startup.signature"), selected.signature.signer ?? "—"],
                [t("services.firstSeen"), formatDateTime(selected.firstSeen, lang)],
                [t("services.lastSeen"), formatDateTime(selected.lastSeen, lang)],
              ]}
            />
            <div>
              <p className="mb-1.5 text-xs font-semibold text-ink">{t("services.commandLine")}</p>
              <pre className="max-h-40 overflow-auto whitespace-pre-wrap break-all rounded-lg border border-line bg-canvas p-3 font-mono text-[0.7rem] leading-5">
                {selected.commandLine ?? "—"}
              </pre>
            </div>
            <p className="text-[0.7rem] leading-5 text-muted">{t("startup.shortcutNote")}</p>
          </div>
        ) : null}
      </Drawer>
    </div>
  );
}
