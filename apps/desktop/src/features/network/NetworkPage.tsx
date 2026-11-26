import { useEffect, useMemo, useState } from "react";
import { NetworkIcon } from "../../components/icons";
import {
  Badge,
  Button,
  Card,
  DefinitionList,
  Drawer,
  EmptyState,
  ErrorState,
  LoadingBlock,
  PageHeader,
  Pagination,
  SearchInput,
  SelectField,
} from "../../components/ui";
import { useI18n } from "../../i18n";
import { errorMessage } from "../../lib/api";
import { basename, formatDateTime, formatRelative, shorten } from "../../lib/format";
import { useDebouncedValue, usePagedState, usePoll } from "../../lib/hooks";
import type { NetworkConnection, Paged } from "../../lib/types";

export function NetworkPage() {
  const { t, lang } = useI18n();
  const [search, setSearch] = useState("");
  const [protocol, setProtocol] = useState("");
  const [externalOnly, setExternalOnly] = useState(false);
  const [group, setGroup] = useState(false);
  const { limit, offset, setOffset, changeLimit } = usePagedState();
  const [selected, setSelected] = useState<NetworkConnection | null>(null);
  const debounced = useDebouncedValue(search);

  useEffect(() => {
    void debounced;
    void protocol;
    void externalOnly;
    setOffset(0);
  }, [debounced, protocol, externalOnly, setOffset]);

  const network = usePoll<Paged<NetworkConnection>>(
    "list_network",
    {
      search: debounced || undefined,
      protocol: protocol || undefined,
      externalOnly,
      limitCount: limit,
      offsetCount: offset,
    },
    6_000,
  );

  const items = network.data?.items ?? [];
  const groups = useMemo(() => {
    const map = new Map<string, NetworkConnection[]>();
    for (const connection of items) {
      const key = connection.processName ?? basename(connection.imagePath);
      const list = map.get(key) ?? [];
      list.push(connection);
      map.set(key, list);
    }
    return [...map.entries()].sort(([left], [right]) => left.localeCompare(right));
  }, [items]);

  return (
    <div className="space-y-5">
      <PageHeader
        eyebrow={t("nav.monitor")}
        title={t("network.title")}
        description={t("network.subtitle")}
        actions={
          <Button variant="secondary" icon={<NetworkIcon size={15} />} onClick={network.refresh}>
            {t("common.refresh")}
          </Button>
        }
      />

      <Card padded={false}>
        <div className="flex flex-wrap items-center gap-2 px-4 py-3">
          <SearchInput
            value={search}
            onChange={setSearch}
            placeholder={t("network.searchPlaceholder")}
            className="min-w-56 flex-1"
          />
          <SelectField
            label={t("network.protocol")}
            value={protocol}
            onChange={setProtocol}
            options={[
              { value: "", label: t("common.all") },
              { value: "tcp", label: "TCP" },
              { value: "udp", label: "UDP" },
            ]}
          />
          <Button
            size="sm"
            variant={externalOnly ? "primary" : "secondary"}
            onClick={() => setExternalOnly((value) => !value)}
            aria-pressed={externalOnly}
          >
            {t("network.externalOnly")}
          </Button>
          <Button
            size="sm"
            variant={group ? "primary" : "secondary"}
            onClick={() => setGroup((value) => !value)}
            aria-pressed={group}
          >
            {t("network.groupByProcess")}
          </Button>
        </div>

        {network.error ? (
          <div className="px-4 pb-3">
            <ErrorState message={errorMessage(network.error)} onRetry={network.refresh} compact />
          </div>
        ) : null}

        {group ? (
          <div className="space-y-3 px-4 pb-4">
            {groups.map(([processName, connections]) => (
              <div key={processName} className="rounded-xl border border-line bg-canvas/40">
                <div className="flex items-center justify-between gap-3 border-b border-line/70 px-3 py-2">
                  <div className="min-w-0">
                    <p className="truncate text-sm font-semibold text-ink">{processName}</p>
                    <p className="truncate text-[0.68rem] text-muted">
                      PID {connections[0]?.pid} · {shorten(connections[0]?.imagePath, 70)}
                    </p>
                  </div>
                  <Badge tone="neutral">{connections.length}</Badge>
                </div>
                <div className="overflow-x-auto">
                  <table className="data-table">
                    <thead>
                      <tr>
                        <th>{t("network.process")}</th>
                        <th>{t("network.local")}</th>
                        <th>{t("network.remote")}</th>
                        <th>{t("network.protocol")}</th>
                        <th>{t("network.state")}</th>
                        <th>{t("network.sessions")}</th>
                        <th>{t("network.lastSeen")}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {connections.map((connection) => (
                        <ConnectionRow
                          key={connection.identity}
                          connection={connection}
                          onSelect={() => setSelected(connection)}
                        />
                      ))}
                    </tbody>
                  </table>
                </div>
              </div>
            ))}
            {!groups.length && !network.loading ? (
              <EmptyState title={t("common.noData")} icon={<NetworkIcon size={20} />} />
            ) : null}
          </div>
        ) : (
          <div className="overflow-x-auto">
            <table className="data-table">
              <thead>
                <tr>
                  <th>{t("network.process")}</th>
                  <th>{t("network.local")}</th>
                  <th>{t("network.remote")}</th>
                  <th>{t("network.protocol")}</th>
                  <th>{t("network.state")}</th>
                  <th>{t("network.sessions")}</th>
                  <th>{t("network.lastSeen")}</th>
                </tr>
              </thead>
              <tbody>
                {items.map((connection) => (
                  <ConnectionRow
                    key={connection.identity}
                    connection={connection}
                    onSelect={() => setSelected(connection)}
                  />
                ))}
              </tbody>
            </table>
          </div>
        )}

        {network.loading && !network.data ? (
          <div className="p-4">
            <LoadingBlock rows={6} />
          </div>
        ) : null}

        <Pagination
          total={network.data?.total ?? 0}
          limit={limit}
          offset={network.data?.offset ?? 0}
          onChange={setOffset}
          onPageSizeChange={changeLimit}
        />
      </Card>

      <p className="px-1 text-[0.7rem] leading-5 text-muted">{t("network.coverage")}</p>

      <Drawer
        open={Boolean(selected)}
        onClose={() => setSelected(null)}
        title={selected?.processName ?? "Network endpoint"}
        subtitle={selected ? `PID ${selected.pid}` : undefined}
      >
        {selected ? (
          <div className="space-y-5">
            <div className="flex flex-wrap gap-2">
              <Badge tone={selected.isExternal ? "warn" : "neutral"}>
                {selected.isExternal ? t("network.external") : t("network.localOnly")}
              </Badge>
              <Badge tone="neutral">{selected.protocol.toUpperCase()}</Badge>
              <Badge tone="neutral">{selected.state}</Badge>
            </div>
            <DefinitionList
              items={[
                [t("network.local"), `${selected.localAddress}:${selected.localPort}`],
                [
                  t("network.remote"),
                  selected.remoteAddress ? `${selected.remoteAddress}:${selected.remotePort}` : "—",
                ],
                [t("network.process"), selected.processName ?? "—"],
                [t("processes.path"), shorten(selected.imagePath, 120)],
                [t("network.firstSeen"), formatDateTime(selected.firstSeen, lang)],
                [t("network.lastSeen"), formatDateTime(selected.lastSeen, lang)],
                [t("network.sessions"), selected.sessionCount],
                [t("processes.scope"), selected.pathScope],
              ]}
            />
            <p className="rounded-lg border border-line bg-canvas p-3 text-[0.7rem] leading-5 text-muted">
              {t("network.coverage")}
            </p>
          </div>
        ) : null}
      </Drawer>
    </div>
  );
}

function ConnectionRow({
  connection,
  onSelect,
}: {
  connection: NetworkConnection;
  onSelect: () => void;
}) {
  const { t, lang } = useI18n();
  return (
    <tr
      className="row-link"
      tabIndex={0}
      onClick={onSelect}
      onKeyDown={(event) => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          onSelect();
        }
      }}
    >
      <td>
        <div className="flex items-center gap-2">
          <span className="truncate text-sm font-medium text-ink">
            {connection.processName ?? "—"}
          </span>
          {connection.isExternal ? <Badge tone="warn">{t("network.external")}</Badge> : null}
        </div>
        <p className="mt-0.5 text-[0.65rem] text-muted">PID {connection.pid}</p>
      </td>
      <td className="whitespace-nowrap font-mono text-[0.7rem] text-muted">
        {connection.localAddress}:{connection.localPort}
      </td>
      <td className="whitespace-nowrap font-mono text-[0.7rem] text-ink">
        {connection.remoteAddress
          ? `${connection.remoteAddress}:${connection.remotePort ?? "—"}`
          : t("network.noRemote")}
      </td>
      <td className="uppercase text-xs text-muted">{connection.protocol}</td>
      <td className="text-xs">{connection.state}</td>
      <td className="numeric text-xs">{connection.sessionCount}</td>
      <td className="whitespace-nowrap text-[0.7rem] text-muted">
        {formatRelative(connection.lastSeen, lang)}
      </td>
    </tr>
  );
}
