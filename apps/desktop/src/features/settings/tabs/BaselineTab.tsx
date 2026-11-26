import { useState } from "react";

import { useBootstrap } from "../../../components/Bootstrap";
import { useToast } from "../../../components/Toast";
import {
  Badge,
  Button,
  Card,
  EmptyState,
  Field,
  LoadingBlock,
  Pagination,
  SelectField,
} from "../../../components/ui";
import { useI18n } from "../../../i18n";
import { call, errorMessage } from "../../../lib/api";
import { formatDateTime } from "../../../lib/format";
import { usePagedState, usePoll } from "../../../lib/hooks";
import type { BaselineItem, Paged, TrustedItem } from "../../../lib/types";

const baselineTypes = [
  { value: "process", key: "baseline.type.process" },
  { value: "service", key: "baseline.type.service" },
  { value: "task", key: "baseline.type.task" },
  { value: "startup", key: "baseline.type.startup" },
  { value: "driver", key: "baseline.type.driver" },
] as const;

function baselineTypeLabel(
  type: string,
  t: (
    key:
      | "baseline.type.process"
      | "baseline.type.service"
      | "baseline.type.task"
      | "baseline.type.startup"
      | "baseline.type.driver"
      | "baseline.allTypes",
  ) => string,
): string {
  const found = baselineTypes.find((entry) => entry.value === type);
  return found ? t(found.key) : t("baseline.allTypes");
}

export function BaselineTab() {
  const { t, lang } = useI18n();
  const { notify } = useToast();
  const { refresh: refreshBootstrap } = useBootstrap();
  const [baselineType, setBaselineType] = useState("");
  const [selectedItem, setSelectedItem] = useState<number | null>(null);
  const [reason, setReason] = useState("");
  const [expiresDays, setExpiresDays] = useState("90");
  const [approving, setApproving] = useState(false);
  const {
    limit: baselineLimit,
    offset: baselineOffset,
    setOffset: setBaselineOffset,
    changeLimit: changeBaselineLimit,
  } = usePagedState();

  const baseline = usePoll<Paged<BaselineItem>>(
    "get_baseline",
    {
      itemState: "unreviewed",
      itemType: baselineType || undefined,
      limitCount: baselineLimit,
      offsetCount: baselineOffset,
    },
    30_000,
  );
  const trusted = usePoll<TrustedItem[]>("list_trusted_items", undefined, 30_000);

  const approve = async () => {
    if (!selectedItem || reason.trim().length < 4) {
      notify(t("errors.validation"), "error");
      return;
    }
    setApproving(true);
    try {
      await call<BaselineItem>("approve_baseline_item", {
        itemId: selectedItem,
        reason: reason.trim(),
        expiresDays: expiresDays ? Number(expiresDays) : null,
      });
      notify(t("common.saved"), "success");
      setReason("");
      setSelectedItem(null);
      baseline.refresh();
      trusted.refresh();
      refreshBootstrap();
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setApproving(false);
    }
  };

  return (
    <div className="grid gap-4 xl:grid-cols-12">
      <Card
        className="xl:col-span-7"
        title={t("settings.baselineReview")}
        subtitle={t("settings.baselineHint")}
      >
        <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
          <SelectField
            label={t("settings.baselineType")}
            value={baselineType}
            onChange={(value) => {
              setBaselineType(value);
              setBaselineOffset(0);
            }}
            options={[
              { value: "", label: t("baseline.allTypes") },
              ...baselineTypes.map((option) => ({
                value: option.value,
                label: t(option.key),
              })),
            ]}
          />
          <span className="text-[0.7rem] text-muted">
            {baseline.data?.total ?? 0} {t("common.items")}
          </span>
        </div>

        {baseline.loading && !baseline.data ? <LoadingBlock rows={5} /> : null}
        {baseline.data?.items.length ? (
          <div className="space-y-2">
            {baseline.data.items.map((item) => (
              <button
                key={item.id}
                type="button"
                onClick={() => setSelectedItem(item.id)}
                className={`w-full rounded-xl border px-3 py-2.5 text-start transition-colors ${
                  selectedItem === item.id
                    ? "border-accent/50 bg-accent-soft/40"
                    : "border-line bg-canvas/40 hover:border-line-strong"
                }`}
              >
                <div className="flex items-center gap-2">
                  <Badge tone="neutral">{baselineTypeLabel(item.itemType, t)}</Badge>
                  <span className="min-w-0 flex-1 truncate text-xs font-medium text-ink">
                    {item.displayName}
                  </span>
                  <span className="text-[0.65rem] text-muted">
                    {item.state === "unreviewed"
                      ? t("baseline.state.unreviewed")
                      : item.state === "trusted"
                        ? t("baseline.state.trusted")
                        : item.state}
                  </span>
                </div>
                <p className="mt-1 truncate font-mono text-[0.62rem] text-muted">{item.itemKey}</p>
              </button>
            ))}
          </div>
        ) : (
          <EmptyState title={t("settings.noBaseline")} />
        )}

        <div className="mt-3">
          <Pagination
            total={baseline.data?.total ?? 0}
            limit={baselineLimit}
            offset={baseline.data?.offset ?? 0}
            onChange={setBaselineOffset}
            onPageSizeChange={changeBaselineLimit}
          />
        </div>

        <div className="mt-4 space-y-3 border-t border-line pt-4">
          <Field label={t("settings.approvalReason")}>
            <textarea
              value={reason}
              onChange={(event) => setReason(event.target.value)}
              placeholder={t("settings.approvalPlaceholder")}
              rows={2}
              maxLength={500}
              className="w-full rounded-lg border border-line bg-raised px-3 py-2 text-sm text-ink placeholder:text-muted/70 focus:border-accent/50 focus:outline-none focus:ring-2 focus:ring-accent/20"
            />
          </Field>
          <Field label={t("settings.expiresDays")}>
            <input
              type="number"
              min={0}
              max={3650}
              value={expiresDays}
              onChange={(event) => setExpiresDays(event.target.value)}
              className="h-9.5 w-full rounded-lg border border-line bg-raised px-3 text-sm text-ink focus:border-accent/50 focus:outline-none focus:ring-2 focus:ring-accent/20"
            />
          </Field>
          <Button
            variant="primary"
            size="sm"
            loading={approving}
            disabled={!selectedItem}
            onClick={approve}
          >
            {t("settings.approve")}
          </Button>
        </div>
      </Card>

      <Card className="xl:col-span-5" title={t("settings.trustedItems")}>
        {trusted.data?.length ? (
          <ul className="space-y-2">
            {trusted.data.map((item) => (
              <li
                key={item.id}
                className="rounded-xl border border-line bg-canvas/40 px-3 py-2.5 text-[0.7rem] leading-5"
              >
                <div className="flex items-center gap-2">
                  <Badge tone="neutral">{item.itemType}</Badge>
                  <span className="font-mono text-muted">{item.itemKey}</span>
                </div>
                <p className="mt-1 text-ink">{item.reason}</p>
                <p className="mt-0.5 text-muted">
                  {formatDateTime(item.trustedAt, lang)}
                  {item.expiresAt
                    ? ` · ${t("settings.expires")} ${formatDateTime(item.expiresAt, lang)}`
                    : ""}
                </p>
              </li>
            ))}
          </ul>
        ) : (
          <p className="text-[0.7rem] text-muted">{t("settings.noTrusted")}</p>
        )}
      </Card>
    </div>
  );
}
