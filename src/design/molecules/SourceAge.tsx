/** Age of a reading. The full date is available on hover and in the detail view. */
export function SourceAge({ text, dateTime, title }: { text: string; dateTime: string; title: string }) {
  return (
    <time dateTime={dateTime} title={title} className="text-small text-muted">
      {text}
    </time>
  );
}
