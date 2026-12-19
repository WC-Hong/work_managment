import { KeyboardEvent, useEffect, useState } from "react";
import { formatEstimate, parseEstimate } from "./estimate";

interface Props {
  hours: number;
  /** 輸入合法時呼叫；不合法時還原成原本的值。 */
  onCommit: (hours: number) => void;
  autoFocus?: boolean;
  onCancel?: () => void;
}

/** 預估工時的文字輸入框：按 Enter 或失去焦點時解析並送出。 */
export function EstimateInput({ hours, onCommit, autoFocus, onCancel }: Props) {
  const [text, setText] = useState(formatEstimate(hours));

  useEffect(() => setText(formatEstimate(hours)), [hours]);

  function commit() {
    const parsed = parseEstimate(text);
    if (parsed === null) {
      setText(formatEstimate(hours));
      onCancel?.();
    } else {
      setText(formatEstimate(parsed));
      onCommit(parsed);
    }
  }

  function onKeyDown(e: KeyboardEvent<HTMLInputElement>) {
    if (e.key === "Enter") {
      e.preventDefault();
      e.currentTarget.blur();
    } else if (e.key === "Escape") {
      setText(formatEstimate(hours));
      onCancel?.();
    }
  }

  return (
    <input
      type="text"
      value={text}
      autoFocus={autoFocus}
      placeholder="例：1d 1h、1.5d、12"
      onChange={(e) => setText(e.target.value)}
      onBlur={commit}
      onKeyDown={onKeyDown}
    />
  );
}
