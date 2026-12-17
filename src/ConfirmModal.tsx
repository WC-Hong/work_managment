import { createPortal } from "react-dom";
import { Modal } from "./Modal";

interface Props {
  title: string;
  message: string;
  confirmLabel: string;
  onConfirm: () => void;
  onCancel: () => void;
}

/** 主視窗內的確認框，疊在目前的 modal 上面，不另開原生視窗。 */
export function ConfirmModal({ title, message, confirmLabel, onConfirm, onCancel }: Props) {
  // 掛到 body，避免被外層 modal 的捲動區域裁掉。
  return createPortal(
    <Modal title={title}>
      <p>{message}</p>
      <div className="actions">
        <button type="button" onClick={onCancel} autoFocus>
          取消
        </button>
        <button type="button" className="danger" onClick={onConfirm}>
          {confirmLabel}
        </button>
      </div>
    </Modal>,
    document.body,
  );
}
