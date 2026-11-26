import { Badge, Switch } from "../../../components/ui";

export function CoverageReadRow({
  label,
  state,
  readableLabel,
  unauthorizedLabel,
}: {
  label: string;
  state?: string;
  readableLabel: string;
  unauthorizedLabel: string;
}) {
  const readable = state === "healthy";
  return (
    <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-line bg-canvas/40 px-3 py-2.5">
      <span className="text-xs font-medium text-ink">{label}</span>
      <Badge tone={readable ? "success" : state === "unauthorized" ? "danger" : "warn"}>
        {readable ? readableLabel : state === "unauthorized" ? unauthorizedLabel : (state ?? "?")}
      </Badge>
    </div>
  );
}

export function CoverageToggleRow({
  label,
  hint,
  checked,
  disabled,
  status,
  onChange,
}: {
  label: string;
  hint?: string;
  checked: boolean;
  disabled?: boolean;
  status: string;
  onChange: (value: boolean) => void;
}) {
  return (
    <div className="flex items-start justify-between gap-3 rounded-xl border border-line bg-canvas/40 px-3 py-2.5">
      <div className="min-w-0">
        <p className="text-xs font-medium text-ink">{label}</p>
        {hint ? <p className="mt-0.5 text-[0.68rem] leading-5 text-muted">{hint}</p> : null}
        <p className="mt-0.5 text-[0.65rem] text-muted">{status}</p>
      </div>
      <Switch checked={checked} disabled={disabled} label={label} onChange={onChange} />
    </div>
  );
}
