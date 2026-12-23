import { Button } from "../atoms/Button";

interface CopyBlockProps {
  title: string;
  code: string;
  copyLabel: string;
  onCopy: () => void;
}

export function CopyBlock({ title, code, copyLabel, onCopy }: CopyBlockProps) {
  return (
    <figure className="m-0 grid gap-1">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <figcaption className="text-small text-muted">{title}</figcaption>
        <Button variant="quiet" onPress={onCopy}>
          {copyLabel}
        </Button>
      </div>
      <pre dir="ltr" tabIndex={0} className="m-0 overflow-x-auto rounded-control bg-raised p-3 font-mono text-small whitespace-pre select-text">
        {code}
      </pre>
    </figure>
  );
}
