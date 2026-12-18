import { useEffect, useRef, useState } from "react";
import { WorkItem, WorkItemInput } from "./api";

/** 表單裡的詳細工作內容節點；key 是前端用的暫時識別，item_id 由後端配發。 */
export interface FormItem {
  key: string;
  content: string;
  done: boolean;
  children: FormItem[];
}

let nextKey = 0;
const newKey = () => `item-${nextKey++}`;

export const newItem = (): FormItem => ({ key: newKey(), content: "", done: false, children: [] });

export function fromSaved(items: WorkItem[]): FormItem[] {
  return items.map((i) => ({ key: newKey(), content: i.content, done: i.done, children: fromSaved(i.children) }));
}

export function toInput(items: FormItem[]): WorkItemInput[] {
  return items.map((i) => ({ content: i.content, done: i.done, children: toInput(i.children) }));
}

/** 轉成 markdown 清單：每項一行 `- 內容`，每多一層多縮排 2 個空白；不輸出已完成的 checkbox。 */
export function toMarkdown(items: FormItem[], depth = 0): string {
  return items
    .map((i) => {
      const line = `${"  ".repeat(depth)}- ${i.content}`;
      return i.children.length ? `${line}\n${toMarkdown(i.children, depth + 1)}` : line;
    })
    .join("\n");
}

/** 對 key 所在的那一層兄弟套用 `f`。 */
function editSiblings(items: FormItem[], key: string, f: (siblings: FormItem[], index: number) => FormItem[]): FormItem[] {
  const index = items.findIndex((i) => i.key === key);
  if (index >= 0) return f(items, index);
  return items.map((i) => ({ ...i, children: editSiblings(i.children, key, f) }));
}

const update = (items: FormItem[], key: string, patch: Partial<FormItem>) =>
  editSiblings(items, key, (s, i) => s.map((item, j) => (j === i ? { ...item, ...patch } : item)));

const withDone = (item: FormItem, done: boolean): FormItem => ({
  ...item,
  done,
  children: item.children.map((c) => withDone(c, done)),
});

/** 設定 key 的完成狀態並連動子孫；取消完成時祖先也一併取消，維持「父完成 ⇒ 子全完成」。 */
export function setDone(items: FormItem[], key: string, done: boolean): FormItem[] {
  return items.map((item) => {
    if (item.key === key) return withDone(item, done);
    const children = setDone(item.children, key, done);
    if (children.every((c, i) => c === item.children[i])) return item;
    return { ...item, done: done ? item.done : false, children };
  });
}

const addChild = (items: FormItem[], key: string) =>
  editSiblings(items, key, (s, i) =>
    s.map((item, j) => (j === i ? { ...item, children: [...item.children, newItem()] } : item)),
  );

const remove = (items: FormItem[], key: string) => editSiblings(items, key, (s, i) => s.filter((_, j) => j !== i));

const move = (items: FormItem[], key: string, delta: -1 | 1) =>
  editSiblings(items, key, (s, i) => {
    const target = i + delta;
    if (target < 0 || target >= s.length) return s;
    const next = [...s];
    [next[i], next[target]] = [next[target], next[i]];
    return next;
  });

interface Props {
  items: FormItem[];
  onChange: (items: FormItem[]) => void;
}

export function WorkItemTree({ items, onChange }: Props) {
  const [copyNotice, setCopyNotice] = useState<string | null>(null);
  const noticeTimer = useRef<number>(undefined);
  useEffect(() => () => window.clearTimeout(noticeTimer.current), []);

  async function copy() {
    let notice = "已複製";
    try {
      await navigator.clipboard.writeText(toMarkdown(items));
    } catch (err) {
      notice = `複製失敗：${err}`;
    }
    setCopyNotice(notice);
    window.clearTimeout(noticeTimer.current);
    noticeTimer.current = window.setTimeout(() => setCopyNotice(null), 1500);
  }

  return (
    <div className="items">
      <Level items={items} depth={0} root={items} onChange={onChange} />
      <div className="items-actions">
        <button type="button" onClick={() => onChange([...items, newItem()])}>
          ＋ 增加工作內容
        </button>
        <button type="button" title="複製成 markdown 清單" disabled={items.length === 0} onClick={copy}>
          複製
        </button>
        {copyNotice && <span className="hint" role="status">{copyNotice}</span>}
      </div>
    </div>
  );
}

function Level({
  items,
  depth,
  root,
  onChange,
}: {
  items: FormItem[];
  depth: number;
  root: FormItem[];
  onChange: (items: FormItem[]) => void;
}) {
  return (
    <>
      {items.map((item, index) => (
        <div key={item.key}>
          <div className="item-row" style={{ paddingLeft: depth * 24 }}>
            <input
              type="checkbox"
              title="已完成"
              checked={item.done}
              onChange={(e) => onChange(setDone(root, item.key, e.target.checked))}
            />
            <input
              type="text"
              maxLength={255}
              value={item.content}
              placeholder="工作內容"
              onChange={(e) => onChange(update(root, item.key, { content: e.target.value }))}
            />
            <button type="button" title="增加子工作" onClick={() => onChange(addChild(root, item.key))}>
              ＋子工作
            </button>
            <button
              type="button"
              title="上移"
              disabled={index === 0}
              onClick={() => onChange(move(root, item.key, -1))}
            >
              ↑
            </button>
            <button
              type="button"
              title="下移"
              disabled={index === items.length - 1}
              onClick={() => onChange(move(root, item.key, 1))}
            >
              ↓
            </button>
            <button type="button" className="danger" title="刪除（含子工作）" onClick={() => onChange(remove(root, item.key))}>
              ✕
            </button>
          </div>
          <Level items={item.children} depth={depth + 1} root={root} onChange={onChange} />
        </div>
      ))}
    </>
  );
}
