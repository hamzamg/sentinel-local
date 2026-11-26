import { useEffect, useState } from "react";
import { ShieldIcon } from "../../components/icons";
import {
  Button,
  Card,
  EmptyState,
  ErrorState,
  LoadingBlock,
  NewBadge,
  PageHeader,
  Pagination,
  ScopeBadge,
  SearchInput,
  SelectField,
  SignatureBadge,
} from "../../components/ui";
import { useI18n } from "../../i18n";
import { errorMessage } from "../../lib/api";
import { formatRelative, scopeKey, shorten } from "../../lib/format";
import { useDebouncedValue, usePagedState, usePoll } from "../../lib/hooks";
import type { Paged, PathScope, ProcessInfo } from "../../lib/types";
import { ProcessDetailDrawer } from "./ProcessDetailDrawer";

const scopes: PathScope[] = [
  "windows",
  "program_files",
  "driver_store",
  "user_profile",
  "temp",
  "appdata",
  "downloads",
  "public",
  "programdata",
  "other",
];

export function ProcessesPage() {
  const { t, lang } = useI18n();
  const [search, setSearch] = useState("");
  const [scope, setScope] = useState("");
  const { limit, offset, setOffset, changeLimit } = usePagedState();
  const [selected, setSelected] = useState<ProcessInfo | null>(null);
  const debounced = useDebouncedValue(search);

  useEffect(() => {
    void debounced;
    void scope;
    setOffset(0);
  }, [debounced, scope, setOffset]);

  const processes = usePoll<Paged<ProcessInfo>>(
    "list_processes",
    {
      search: debounced || undefined,
      scope: scope || undefined,
      limitCount: limit,
      offsetCount: offset,
    },
    6_000,
  );

  const items = processes.data?.items ?? [];

  return (
    <div className="space-y-5">
      <PageHeader
        eyebrow={t("nav.monitor")}
        title={t("processes.title")}
        description={t("processes.subtitle")}
        actions={
          <Button
            variant="secondary"
            icon={<ShieldIcon size={15} />}
            onClick={() => processes.refresh()}
          >
            {t("common.refresh")}
          </Button>
        }
      />

      <Card padded={false}>
        <div className="flex flex-wrap items-center gap-2 px-4 py-3">
          <SearchInput
            value={search}
            onChange={setSearch}
            placeholder={t("processes.searchPlaceholder")}
            className="min-w-56 flex-1"
          />
          <SelectField
            label={t("processes.scope")}
            value={scope}
            onChange={setScope}
            options={[
              { value: "", label: t("common.all") },
              ...scopes.map((value) => ({ value, label: t(scopeKey(value)) })),
            ]}
          />
        </div>
        {processes.error ? (
          <div className="px-4 pb-3">
            <ErrorState
              message={errorMessage(processes.error)}
              onRetry={processes.refresh}
              compact
            />
          </div>
        ) : null}
        <div className="overflow-x-auto">
          <table className="data-table">
            <thead>
              <tr>
                <th>{t("processes.name")}</th>
                <th>{t("processes.pid")}</th>
                <th>{t("processes.user")}</th>
                <th>{t("processes.path")}</th>
                <th>{t("processes.scope")}</th>
                <th>{t("processes.signature")}</th>
                <th>{t("processes.firstSeen")}</th>
              </tr>
            </thead>
            <tbody>
              {items.map((process) => (
                <tr
                  key={process.identity}
                  className="row-link"
                  tabIndex={0}
                  onClick={() => setSelected(process)}
                  onKeyDown={(event) => {
                    if (event.key === "Enter" || event.key === " ") {
                      event.preventDefault();
                      setSelected(process);
                    }
                  }}
                >
                  <td>
                    <div className="flex items-center gap-2">
                      <span className="font-medium text-ink">{process.name}</span>
                      {process.isNew ? <NewBadge /> : null}
                    </div>
                  </td>
                  <td className="numeric text-muted">{process.pid}</td>
                  <td className="max-w-48 truncate text-xs text-muted">{process.user ?? "—"}</td>
                  <td className="max-w-80 text-xs text-muted" title={process.imagePath ?? ""}>
                    {shorten(process.imagePath, 62)}
                  </td>
                  <td>
                    <ScopeBadge scope={process.pathScope} />
                  </td>
                  <td>
                    <SignatureBadge status={process.signature.status} />
                  </td>
                  <td className="whitespace-nowrap text-[0.7rem] text-muted">
                    {formatRelative(process.firstSeen, lang)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {!items.length && !processes.loading ? (
          <EmptyState title={t("common.noData")} description={t("processes.subtitle")} />
        ) : null}
        {processes.loading && !processes.data ? (
          <div className="p-4">
            <LoadingBlock />
          </div>
        ) : null}
        <Pagination
          total={processes.data?.total ?? 0}
          limit={limit}
          offset={processes.data?.offset ?? 0}
          onChange={setOffset}
          onPageSizeChange={changeLimit}
        />
      </Card>

      <ProcessDetailDrawer
        selected={selected}
        onClose={() => setSelected(null)}
        onChanged={() => processes.refresh()}
      />
    </div>
  );
}
