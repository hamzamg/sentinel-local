import { useEffect, useState } from "react";
import { CalendarIcon } from "../../components/icons";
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
import type { Paged, ScheduledTaskInfo } from "../../lib/types";

export function TasksPage() {
  const { t, lang } = useI18n();
  const [search, setSearch] = useState("");
  const [includeAbsent, setIncludeAbsent] = useState(false);
  const { limit, offset, setOffset, changeLimit } = usePagedState();
  const [selected, setSelected] = useState<ScheduledTaskInfo | null>(null);
  const debounced = useDebouncedValue(search);

  useEffect(() => {
    void debounced;
    void includeAbsent;
    setOffset(0);
  }, [debounced, includeAbsent, setOffset]);

  const tasks = usePoll<Paged<ScheduledTaskInfo>>(
    "list_tasks",
    { search: debounced || undefined, includeAbsent, limitCount: limit, offsetCount: offset },
    30_000,
  );
  const items = tasks.data?.items ?? [];

  return (
    <div className="space-y-5">
      <PageHeader
        eyebrow={t("nav.monitor")}
        title={t("tasks.title")}
        description={t("tasks.subtitle")}
        actions={
          <Button variant="secondary" icon={<CalendarIcon size={15} />} onClick={tasks.refresh}>
            {t("common.refresh")}
          </Button>
        }
      />
      <Card padded={false}>
        <div className="flex flex-wrap items-center gap-2 px-4 py-3">
          <SearchInput
            value={search}
            onChange={setSearch}
            placeholder={t("tasks.searchPlaceholder")}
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
        {tasks.error ? (
          <div className="px-4 pb-3">
            <ErrorState message={errorMessage(tasks.error)} onRetry={tasks.refresh} compact />
          </div>
        ) : null}
        <div className="overflow-x-auto">
          <table className="data-table">
            <thead>
              <tr>
                <th>{t("tasks.task")}</th>
                <th>{t("tasks.state")}</th>
                <th>{t("tasks.principal")}</th>
                <th>{t("tasks.runLevel")}</th>
                <th>{t("tasks.actions")}</th>
                <th>{t("startup.signature")}</th>
                <th>{t("tasks.lastRun")}</th>
                <th>{t("tasks.nextRun")}</th>
              </tr>
            </thead>
            <tbody>
              {items.map((task) => (
                <tr
                  key={task.taskKey}
                  className="row-link"
                  tabIndex={0}
                  onClick={() => setSelected(task)}
                  onKeyDown={(event) => {
                    if (event.key === "Enter" || event.key === " ") {
                      event.preventDefault();
                      setSelected(task);
                    }
                  }}
                >
                  <td>
                    <div className="flex items-center gap-2">
                      <span className="font-medium text-ink">{task.taskName}</span>
                      {task.isNew ? <NewBadge /> : null}
                    </div>
                    <p className="mt-0.5 max-w-64 truncate text-[0.65rem] text-muted">
                      {task.taskPath}
                    </p>
                  </td>
                  <td>
                    <Badge tone={task.state === "Ready" ? "success" : "neutral"}>
                      {task.state || "—"}
                    </Badge>
                  </td>
                  <td className="max-w-44 truncate text-xs text-muted">{task.principal ?? "—"}</td>
                  <td className="text-xs text-muted">{task.runLevel ?? "—"}</td>
                  <td className="max-w-72 text-xs text-muted">
                    {task.actionSummaries[0] ? shorten(task.actionSummaries[0], 54) : "—"}
                  </td>
                  <td>
                    <SignatureBadge status={task.signature.status} />
                  </td>
                  <td className="whitespace-nowrap text-[0.7rem] text-muted">
                    {formatDateTime(task.lastRun, lang)}
                  </td>
                  <td className="whitespace-nowrap text-[0.7rem] text-muted">
                    {formatDateTime(task.nextRun, lang)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {!items.length && !tasks.loading ? (
          <EmptyState title={t("common.noData")} icon={<CalendarIcon size={20} />} />
        ) : null}
        {tasks.loading && !tasks.data ? (
          <div className="p-4">
            <LoadingBlock />
          </div>
        ) : null}
        <Pagination
          total={tasks.data?.total ?? 0}
          limit={limit}
          offset={tasks.data?.offset ?? 0}
          onChange={setOffset}
          onPageSizeChange={changeLimit}
        />
      </Card>

      <Drawer
        open={Boolean(selected)}
        onClose={() => setSelected(null)}
        title={selected?.taskName ?? t("tasks.task")}
        subtitle={selected?.taskPath}
        wide
      >
        {selected ? (
          <div className="space-y-5">
            <div className="flex flex-wrap gap-2">
              <Badge tone={selected.state === "Ready" ? "success" : "neutral"}>
                {selected.state || "—"}
              </Badge>
              <Badge tone="neutral">{selected.runLevel ?? "—"}</Badge>
              <SignatureBadge status={selected.signature.status} />
              {selected.isNew ? <NewBadge /> : null}
            </div>
            <DefinitionList
              items={[
                [t("tasks.author"), selected.author ?? "—"],
                [t("tasks.principal"), selected.principal ?? "—"],
                [t("tasks.lastRun"), formatDateTime(selected.lastRun, lang)],
                [t("tasks.nextRun"), formatDateTime(selected.nextRun, lang)],
                [t("tasks.lastResult"), selected.lastResult ?? "—"],
                [t("startup.signature"), selected.signature.signer ?? "—"],
                [t("services.firstSeen"), formatDateTime(selected.firstSeen, lang)],
              ]}
            />
            <div>
              <p className="mb-1.5 text-xs font-semibold text-ink">{t("tasks.actions")}</p>
              <ul className="space-y-1.5">
                {selected.actionSummaries.map((action) => (
                  <li
                    key={action}
                    className="break-all rounded-lg border border-line bg-canvas px-3 py-2 font-mono text-[0.7rem] text-muted"
                  >
                    {action}
                  </li>
                ))}
                {!selected.actionSummaries.length ? (
                  <li className="text-xs text-muted">—</li>
                ) : null}
              </ul>
              <p className="mt-1.5 text-[0.68rem] text-muted">{t("tasks.argumentsHidden")}</p>
            </div>
            <div>
              <p className="mb-1.5 text-xs font-semibold text-ink">{t("tasks.triggers")}</p>
              <div className="flex flex-wrap gap-1.5">
                {selected.triggers.length ? (
                  selected.triggers.map((trigger) => (
                    <Badge key={trigger} tone="neutral">
                      {trigger}
                    </Badge>
                  ))
                ) : (
                  <span className="text-xs text-muted">—</span>
                )}
              </div>
            </div>
          </div>
        ) : null}
      </Drawer>
    </div>
  );
}
