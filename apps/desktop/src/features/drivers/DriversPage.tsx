import { useEffect, useState } from "react";
import { DriveIcon } from "../../components/icons";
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
import type { DriverInfo, Paged } from "../../lib/types";

export function DriversPage() {
  const { t, lang } = useI18n();
  const [search, setSearch] = useState("");
  const [includeAbsent, setIncludeAbsent] = useState(false);
  const { limit, offset, setOffset, changeLimit } = usePagedState();
  const [selected, setSelected] = useState<DriverInfo | null>(null);
  const debounced = useDebouncedValue(search);

  useEffect(() => {
    void debounced;
    void includeAbsent;
    setOffset(0);
  }, [debounced, includeAbsent, setOffset]);

  const drivers = usePoll<Paged<DriverInfo>>(
    "list_drivers",
    { search: debounced || undefined, includeAbsent, limitCount: limit, offsetCount: offset },
    30_000,
  );
  const items = drivers.data?.items ?? [];

  return (
    <div className="space-y-5">
      <PageHeader
        eyebrow={t("nav.monitor")}
        title={t("drivers.title")}
        description={t("drivers.subtitle")}
        actions={
          <Button variant="secondary" icon={<DriveIcon size={15} />} onClick={drivers.refresh}>
            {t("common.refresh")}
          </Button>
        }
      />
      <Card padded={false}>
        <div className="flex flex-wrap items-center gap-2 px-4 py-3">
          <SearchInput
            value={search}
            onChange={setSearch}
            placeholder={t("drivers.searchPlaceholder")}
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
        {drivers.error ? (
          <div className="px-4 pb-3">
            <ErrorState message={errorMessage(drivers.error)} onRetry={drivers.refresh} compact />
          </div>
        ) : null}
        <div className="overflow-x-auto">
          <table className="data-table">
            <thead>
              <tr>
                <th>{t("drivers.name")}</th>
                <th>{t("drivers.state")}</th>
                <th>{t("drivers.startMode")}</th>
                <th>{t("drivers.path")}</th>
                <th>{t("drivers.signature")}</th>
                <th>{t("services.firstSeen")}</th>
              </tr>
            </thead>
            <tbody>
              {items.map((driver) => (
                <tr
                  key={driver.name}
                  className="row-link"
                  tabIndex={0}
                  onClick={() => setSelected(driver)}
                  onKeyDown={(event) => {
                    if (event.key === "Enter" || event.key === " ") {
                      event.preventDefault();
                      setSelected(driver);
                    }
                  }}
                >
                  <td>
                    <div className="flex items-center gap-2">
                      <span className="font-medium text-ink">{driver.name}</span>
                      {driver.isNew ? <NewBadge /> : null}
                    </div>
                    <p className="mt-0.5 text-[0.65rem] text-muted">{driver.displayName}</p>
                  </td>
                  <td>
                    <Badge tone={driver.state === "Running" ? "success" : "neutral"}>
                      {driver.state || "—"}
                    </Badge>
                  </td>
                  <td className="text-xs text-muted">{driver.startMode || "—"}</td>
                  <td className="max-w-96 text-xs text-muted" title={driver.imagePath ?? ""}>
                    {shorten(driver.imagePath, 72)}
                  </td>
                  <td>
                    <SignatureBadge status={driver.signature.status} />
                  </td>
                  <td className="whitespace-nowrap text-[0.7rem] text-muted">
                    {formatDateTime(driver.firstSeen, lang)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {!items.length && !drivers.loading ? (
          <EmptyState title={t("common.noData")} icon={<DriveIcon size={20} />} />
        ) : null}
        {drivers.loading && !drivers.data ? (
          <div className="p-4">
            <LoadingBlock />
          </div>
        ) : null}
        <Pagination
          total={drivers.data?.total ?? 0}
          limit={limit}
          offset={drivers.data?.offset ?? 0}
          onChange={setOffset}
          onPageSizeChange={changeLimit}
        />
      </Card>

      <Drawer
        open={Boolean(selected)}
        onClose={() => setSelected(null)}
        title={selected?.displayName || selected?.name || t("drivers.name")}
        subtitle={selected?.imagePath}
      >
        {selected ? (
          <div className="space-y-5">
            <div className="flex flex-wrap gap-2">
              <Badge tone={selected.state === "Running" ? "success" : "neutral"}>
                {selected.state || "—"}
              </Badge>
              <Badge tone="neutral">{selected.startMode || "—"}</Badge>
              <SignatureBadge status={selected.signature.status} />
              {selected.isNew ? <NewBadge /> : null}
            </div>
            <DefinitionList
              items={[
                [t("drivers.name"), selected.name],
                [t("drivers.path"), shorten(selected.imagePath, 140)],
                [t("drivers.signature"), selected.signature.signer ?? "—"],
                [t("services.firstSeen"), formatDateTime(selected.firstSeen, lang)],
                [t("services.lastSeen"), formatDateTime(selected.lastSeen, lang)],
              ]}
            />
            <p className="text-[0.7rem] leading-5 text-muted">
              {t("drivers.subtitle")} {t("app.disclaimer")}
            </p>
          </div>
        ) : null}
      </Drawer>
    </div>
  );
}
