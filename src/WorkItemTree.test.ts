import { describe, expect, it } from "vitest";
import { FormItem, setDone, toMarkdown } from "./WorkItemTree";

const node = (key: string, done: boolean, children: FormItem[] = []): FormItem => ({ key, content: key, done, children });

const doneOf = (items: FormItem[]): Record<string, boolean> =>
  Object.fromEntries(items.flatMap((i) => [[i.key, i.done], ...Object.entries(doneOf(i.children))]));

describe("setDone", () => {
  it("checking a parent checks all its descendants", () => {
    const tree = [node("a", false, [node("b", false, [node("c", false)])]), node("d", false)];
    expect(doneOf(setDone(tree, "a", true))).toEqual({ a: true, b: true, c: true, d: false });
  });

  it("unchecking a child unchecks its ancestors but not siblings", () => {
    const tree = [node("a", true, [node("b", true, [node("c", true)]), node("e", true)])];
    expect(doneOf(setDone(tree, "c", false))).toEqual({ a: false, b: false, c: false, e: true });
  });

  it("checking a child leaves ancestors unchanged", () => {
    const tree = [node("a", false, [node("b", false), node("c", false)])];
    expect(doneOf(setDone(tree, "b", true))).toEqual({ a: false, b: true, c: false });
  });
});

describe("toMarkdown", () => {
  it("依順序深度優先輸出，每多一層多縮排 2 個空白", () => {
    const tree = [node("a", false, [node("b", false, [node("c", false)]), node("d", false)]), node("e", false)];
    expect(toMarkdown(tree)).toBe("- a\n  - b\n    - c\n  - d\n- e");
  });

  it("忽略已完成，不輸出 checkbox", () => {
    expect(toMarkdown([node("a", true, [node("b", false)])])).toBe("- a\n  - b");
  });

  it("內容空白的項目照原樣輸出", () => {
    expect(toMarkdown([{ key: "x", content: "", done: false, children: [] }])).toBe("- ");
  });
});
