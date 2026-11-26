import type { ReactNode } from "react";
import { useCallback, useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { classNames } from "../../lib/format";

export function Tooltip({
  label,
  children,
  className,
  disabled = false,
}: {
  label: string;
  children: ReactNode;
  className?: string;
  disabled?: boolean;
}) {
  const anchor = useRef<HTMLSpanElement>(null);
  const timer = useRef<number | null>(null);
  const [open, setOpen] = useState(false);
  const [position, setPosition] = useState({ top: 0, left: 0, rtl: false });

  const hide = useCallback(() => {
    if (timer.current !== null) {
      window.clearTimeout(timer.current);
      timer.current = null;
    }
    setOpen(false);
  }, []);

  const show = useCallback(() => {
    if (disabled) {
      return;
    }
    if (timer.current !== null) {
      window.clearTimeout(timer.current);
    }
    timer.current = window.setTimeout(() => {
      const node = anchor.current;
      if (!node) {
        return;
      }
      const rect = node.getBoundingClientRect();
      const rtl = document.documentElement.dir === "rtl";
      setPosition({
        top: Math.min(Math.max(rect.top + rect.height / 2, 24), window.innerHeight - 24),
        left: rtl ? rect.left - 8 : rect.right + 8,
        rtl,
      });
      setOpen(true);
    }, 90);
  }, [disabled]);

  useEffect(() => {
    if (!open) {
      return;
    }
    window.addEventListener("scroll", hide, true);
    window.addEventListener("resize", hide);
    return () => {
      window.removeEventListener("scroll", hide, true);
      window.removeEventListener("resize", hide);
    };
  }, [hide, open]);

  useEffect(() => () => hide(), [hide]);

  return (
    <>
      {/* biome-ignore lint/a11y/noStaticElementInteractions: hover/focus proxy for the tooltip; the interactive child stays a link or button. */}
      <span
        ref={anchor}
        className={classNames("relative inline-flex", className)}
        onMouseEnter={show}
        onMouseLeave={hide}
        onFocus={show}
        onBlur={hide}
      >
        {children}
        {open
          ? createPortal(
              <span
                role="tooltip"
                style={{
                  top: position.top,
                  left: position.left,
                  transform: position.rtl ? "translate(-100%, -50%)" : "translate(0, -50%)",
                }}
                className="pointer-events-none fixed z-[90] whitespace-nowrap rounded-md border border-line bg-ink px-2 py-1 text-[0.68rem] font-medium text-canvas shadow-float"
              >
                {label}
              </span>,
              document.body,
            )
          : null}
      </span>
    </>
  );
}
