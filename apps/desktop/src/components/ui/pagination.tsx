import { useEffect } from "react";
import { useI18n } from "../../i18n";
import { Button } from "./primitives";

const PAGE_SIZE_OPTIONS = [10, 20, 30, 50, 100];

export function Pagination({
  total,
  limit,
  offset,
  onChange,
  onPageSizeChange,
}: {
  total: number;
  limit: number;
  offset: number;
  onChange: (offset: number) => void;
  onPageSizeChange?: (limit: number) => void;
}) {
  const { t } = useI18n();
  const from = total === 0 ? 0 : offset + 1;
  const to = Math.min(offset + limit, total);

  useEffect(() => {
    if (total <= 0 || offset < total) {
      return;
    }
    const lastPage = Math.max(0, Math.floor((total - 1) / limit) * limit);
    if (lastPage !== offset) {
      onChange(lastPage);
    }
  }, [limit, offset, onChange, total]);

  return (
    <div className="flex flex-wrap items-center justify-between gap-3 border-t border-line/80 px-4 py-3 text-xs text-muted">
      <span>{t("common.showing", { from, to, total })}</span>
      <div className="flex flex-wrap items-center gap-2">
        {onPageSizeChange ? (
          <label className="flex items-center gap-1.5">
            <span>{t("common.rowsPerPage")}</span>
            <select
              value={String(limit)}
              onChange={(event) => onPageSizeChange(Number(event.target.value))}
              className="h-8 rounded-lg border border-line bg-raised px-2 text-xs text-ink focus:border-accent/50 focus:outline-none focus:ring-2 focus:ring-accent/20"
              aria-label={t("common.rowsPerPage")}
            >
              {PAGE_SIZE_OPTIONS.map((value) => (
                <option key={value} value={value}>
                  {value}
                </option>
              ))}
            </select>
          </label>
        ) : null}
        <Button
          size="sm"
          variant="secondary"
          disabled={offset <= 0}
          onClick={() => onChange(Math.max(0, offset - limit))}
        >
          {t("common.previous")}
        </Button>
        <Button
          size="sm"
          variant="secondary"
          disabled={to >= total}
          onClick={() => onChange(offset + limit)}
        >
          {t("common.next")}
        </Button>
      </div>
    </div>
  );
}
