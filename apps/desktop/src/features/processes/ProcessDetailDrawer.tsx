import { useState } from "react";
import { HashIcon, NetworkIcon, ShieldIcon } from "../../components/icons";
import { useToast } from "../../components/Toast";
import {
  AlertStatusBadge,
  Badge,
  Button,
  Card,
  DefinitionList,
  Drawer,
  EmptyState,
  ErrorState,
  LoadingBlock,
  NewBadge,
  ScopeBadge,
  SeverityBadge,
  SignatureBadge,
} from "../../components/ui";
import { useI18n } from "../../i18n";
import { call, errorMessage } from "../../lib/api";
import { formatDateTime, shorten } from "../../lib/format";
import { usePoll } from "../../lib/hooks";
import type { ProcessDetail, ProcessInfo, SignatureInfo } from "../../lib/types";

export function ProcessDetailDrawer({
  selected,
  onClose,
  onChanged,
}: {
  selected: ProcessInfo | null;
  onClose: () => void;
  onChanged: () => void;
}) {
  const { t, lang } = useI18n();
  const { notify } = useToast();
  const [busy, setBusy] = useState(false);
  const detail = usePoll<ProcessDetail>(
    "get_process",
    selected ? { identity: selected.identity } : undefined,
    0,
    Boolean(selected),
  );

  const runAction = async (action: "hash" | "signature") => {
    if (!selected) {
      return;
    }
    setBusy(true);
    try {
      if (action === "hash") {
        const hash = await call<string>("hash_process", { identity: selected.identity });
        notify(hash);
      } else {
        const signature = await call<SignatureInfo>("verify_process_signature", {
          identity: selected.identity,
        });
        notify(`${t("processes.verifySignature")}: ${signature.status}`);
      }
      detail.refresh();
      onChanged();
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setBusy(false);
    }
  };

  return (
    <Drawer
      open={Boolean(selected)}
      onClose={onClose}
      title={selected?.name ?? t("processes.drawerTitle")}
      subtitle={
        selected ? `PID ${selected.pid} · ${selected.pathScope.replaceAll("_", " ")}` : undefined
      }
      wide
      footer={
        selected ? (
          <p className="text-[0.68rem] leading-5 text-muted">{t("processes.redactionNote")}</p>
        ) : null
      }
    >
      {detail.loading && !detail.data ? <LoadingBlock rows={6} /> : null}
      {detail.error ? (
        <ErrorState message={errorMessage(detail.error)} onRetry={detail.refresh} />
      ) : null}
      {detail.data ? (
        <div className="space-y-5">
          <div className="flex flex-wrap gap-2">
            <Badge tone="neutral">PID {detail.data.process.pid}</Badge>
            <ScopeBadge scope={detail.data.process.pathScope} />
            <SignatureBadge status={detail.data.process.signature.status} />
            {detail.data.process.isNew ? <NewBadge /> : null}
          </div>

          <DefinitionList
            items={[
              [t("processes.path"), shorten(detail.data.process.imagePath, 100)],
              [t("processes.parent"), detail.data.process.parentPid ?? "—"],
              [t("processes.user"), detail.data.process.user ?? "—"],
              [t("processes.session"), detail.data.process.sessionId ?? "—"],
              [t("processes.created"), formatDateTime(detail.data.process.creationTime, lang)],
              [t("processes.firstSeen"), formatDateTime(detail.data.process.firstSeen, lang)],
              [t("processes.lastSeen"), formatDateTime(detail.data.process.lastSeen, lang)],
              [t("processes.identity"), detail.data.process.identity],
            ]}
          />

          <Card title={t("processes.commandLine")} subtitle={t("processes.commandLineMissing")}>
            <pre className="max-h-48 overflow-auto whitespace-pre-wrap break-all rounded-lg border border-line bg-canvas p-3 font-mono text-[0.72rem] leading-5 text-ink">
              {detail.data.process.commandLine ?? t("processes.commandLineMissing")}
            </pre>
          </Card>

          <Card
            title={t("processes.signature")}
            actions={
              <Button
                size="sm"
                variant="secondary"
                loading={busy}
                icon={<ShieldIcon size={14} />}
                onClick={() => runAction("signature")}
              >
                {t("processes.verifySignature")}
              </Button>
            }
          >
            <DefinitionList
              items={[
                [
                  t("processes.signature"),
                  <SignatureBadge key="signature" status={detail.data.process.signature.status} />,
                ],
                [t("processes.signatureNoPublisher"), detail.data.process.signature.signer ?? "—"],
                [
                  t("processes.lastSeen"),
                  formatDateTime(detail.data.process.signature.checkedAt, lang),
                ],
              ]}
            />
            {detail.data.process.signature.error ? (
              <p className="mt-3 rounded-lg border border-line bg-canvas px-3 py-2 font-mono text-[0.68rem] text-muted">
                {detail.data.process.signature.error}
              </p>
            ) : null}
          </Card>

          <Card
            title={t("processes.hash")}
            actions={
              <Button
                size="sm"
                variant="secondary"
                loading={busy}
                icon={<HashIcon size={14} />}
                onClick={() => runAction("hash")}
              >
                {t("processes.hashNow")}
              </Button>
            }
          >
            <p className="break-all font-mono text-xs text-ink">
              {detail.data.process.sha256 ?? t("processes.hashUnavailable")}
            </p>
            <p className="mt-2 text-[0.68rem] text-muted">{t("processes.hashHint")}</p>
          </Card>

          <Card title={t("processes.relatedNetwork")} padded={false}>
            {detail.data.network.length ? (
              <table className="data-table">
                <thead>
                  <tr>
                    <th>{t("network.protocol")}</th>
                    <th>{t("network.local")}</th>
                    <th>{t("network.remote")}</th>
                    <th>{t("network.state")}</th>
                    <th>{t("network.sessions")}</th>
                  </tr>
                </thead>
                <tbody>
                  {detail.data.network.map((connection) => (
                    <tr key={connection.identity}>
                      <td className="uppercase">{connection.protocol}</td>
                      <td className="font-mono text-[0.7rem]">
                        {connection.localAddress}:{connection.localPort}
                      </td>
                      <td className="font-mono text-[0.7rem]">
                        {connection.remoteAddress
                          ? `${connection.remoteAddress}:${connection.remotePort ?? "—"}`
                          : "—"}
                      </td>
                      <td>{connection.state}</td>
                      <td className="numeric">{connection.sessionCount}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            ) : (
              <EmptyState title={t("processes.noRelated")} icon={<NetworkIcon size={20} />} />
            )}
          </Card>

          <Card title={t("processes.relatedAlerts")} padded={false}>
            {detail.data.alerts.length ? (
              <ul className="divide-y divide-line/70">
                {detail.data.alerts.map((alert) => (
                  <li key={alert.id} className="flex flex-wrap items-center gap-2 px-4 py-3">
                    <SeverityBadge severity={alert.severity} showScore={alert.score} />
                    <span className="min-w-0 flex-1 truncate text-sm text-ink">{alert.title}</span>
                    <AlertStatusBadge status={alert.status} />
                  </li>
                ))}
              </ul>
            ) : (
              <EmptyState title={t("processes.noRelated")} />
            )}
          </Card>
        </div>
      ) : null}
    </Drawer>
  );
}
