/** 緊急程度、目前狀態等「數值 → 顯示文字」對照表的下拉選項。 */
export function EnumOptions({ labels }: { labels: Record<number, string> }) {
  return (
    <>
      {Object.entries(labels).map(([value, label]) => (
        <option key={value} value={value}>
          {label}
        </option>
      ))}
    </>
  );
}
