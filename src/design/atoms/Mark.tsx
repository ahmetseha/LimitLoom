/** Two interlocking strokes. The tray icons use the same path (`tools/generate-icons.mjs`). */
export function Mark() {
  return (
    <svg viewBox="0 0 24 24" className="size-5 shrink-0 text-accent" fill="none" stroke="currentColor" strokeWidth="2.8" aria-hidden="true">
      <path d="M6 3v11h9M18 21V10H9" transform="translate(2.1 0) skewX(-10)" />
    </svg>
  );
}
