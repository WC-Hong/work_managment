import { ReactNode } from "react";

/** 主視窗內的 modal。點外面不會關閉，只能用視窗內的按鈕關閉。 */
export function Modal({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="modal-backdrop">
      <div className="modal" role="dialog" aria-modal="true" aria-label={title}>
        <h2>{title}</h2>
        {children}
      </div>
    </div>
  );
}
