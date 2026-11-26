import { useEffect, useState } from "react";
import { ServerIcon } from "../../components/icons";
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
import type { Paged, ServiceInfo } from "../../lib/types";

export function ServicesPage() {
  const { t, lang } = useI18n();
  const [search, setSearch] = useState("");
  const [includeAbsent, setIncludeAbsent] = useState(false);
  const { limit, offset, setOffset, changeLimit } = usePagedState();
  const [selected, setSelected] = useState<ServiceInfo | null>(null);
  const debounced = useDebouncedValue(search);

  useEffect(() => {
    void debounced;
    void includeAbsent;
    setOffset(0);
  }, [debounced, includeAbsent, setOffset]);

  const services = usePoll<Paged<ServiceInfo>>(
    "list_services",
    { search: debounced || undefined, includeAbsent, limitCount: limit, offsetCount: offset },
    15_000,
  );

  const items = services.data?.items ?? [];

  return (
    <div className="space-y-5">
      <PageHeader
        eyebrow={t("nav.monitor")}
        title={t("services.title")}
        description={t("services.subtitle")}
        actions={
          <Button variant="secondary" icon={<ServerIcon size={15} />} onClick={services.refresh}>
            {t("common.refresh")}
          </Button>
        }
      />
      <Card padded={false}>
        <div className="flex flex-wrap items-center gap-2 px-4 py-3">
          <SearchInput
            value={search}
            onChange={setSearch}
            placeholder={t("services.searchPlaceholder")}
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
        {services.error ? (
          <div className="px-4 pb-3">
            <ErrorState message={errorMessage(services.error)} onRetry={services.refresh} compact />
          </div>
        ) : null}
        <div className="overflow-x-auto">
          <table className="data-table">
            <thead>
              <tr>
                <th>{t("services.name")}</th>
                <th>{t("services.state")}</th>
                <th>{t("services.startMode")}</th>
                <th>{t("services.account")}</th>
                <th>{t("services.imagePath")}</th>
                <th>{t("startup.signature")}</th>
                <th>{t("services.firstSeen")}</th>
              </tr>
            </thead>
            <tbody>
              {items.map((service) => (
                <tr
                  key={service.name}
                  className="row-link"
                  tabIndex={0}
                  onClick={() => setSelected(service)}
                  onKeyDown={(event) => {
                    if (event.key === "Enter" || event.key === " ") {
                      event.preventDefault();
                      setSelected(service);
                    }
                  }}
                >
                  <td>
                    <div className="flex items-center gap-2">
                      <span className="font-medium text-ink">{service.name}</span>
                      {service.isNew ? <NewBadge /> : null}
                    </div>
                    <p className="mt-0.5 text-[0.65rem] text-muted">{service.displayName}</p>
                  </td>
                  <td>
                    <Badge tone={service.state === "Running" ? "success" : "neutral"}>
                      {service.state || "—"}
                    </Badge>
                  </td>
                  <td className="text-xs text-muted">{service.startMode || "—"}</td>
                  <td className="max-w-48 truncate text-xs text-muted">{service.account || "—"}</td>
                  <td className="max-w-80 text-xs text-muted" title={service.imagePath ?? ""}>
                    {shorten(service.imagePath, 62)}
                  </td>
                  <td>
                    <SignatureBadge status={service.signature.status} />
                  </td>
                  <td className="whitespace-nowrap text-[0.7rem] text-muted">
                    {formatDateTime(service.firstSeen, lang)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {!items.length && !services.loading ? (
          <EmptyState title={t("common.noData")} icon={<ServerIcon size={20} />} />
        ) : null}
        {services.loading && !services.data ? (
          <div className="p-4">
            <LoadingBlock />
          </div>
        ) : null}
        <Pagination
          total={services.data?.total ?? 0}
          limit={limit}
          offset={services.data?.offset ?? 0}
          onChange={setOffset}
          onPageSizeChange={changeLimit}
        />
      </Card>

      <Drawer
        open={Boolean(selected)}
        onClose={() => setSelected(null)}
        title={selected?.displayName ?? selected?.name ?? t("services.name")}
        subtitle={selected?.name}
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
                [t("services.name"), selected.name],
                [t("services.displayName"), selected.displayName],
                [t("services.account"), selected.account || "—"],
                [t("services.imagePath"), shorten(selected.imagePath, 120)],
                [t("startup.signature"), selected.signature.signer ?? "—"],
                [t("services.firstSeen"), formatDateTime(selected.firstSeen, lang)],
                [t("services.lastSeen"), formatDateTime(selected.lastSeen, lang)],
              ]}
            />
            <div>
              <p className="mb-1.5 text-xs font-semibold text-ink">{t("services.commandLine")}</p>
              <pre className="max-h-48 overflow-auto whitespace-pre-wrap break-all rounded-lg border border-line bg-canvas p-3 font-mono text-[0.7rem] leading-5">
                {selected.commandLine ?? "—"}
              </pre>
            </div>
            {selected.imagePath ? (
              <p className="break-all font-mono text-[0.7rem] text-muted">{selected.imagePath}</p>
            ) : null}
          </div>
        ) : null}
      </Drawer>
    </div>
  );
}
