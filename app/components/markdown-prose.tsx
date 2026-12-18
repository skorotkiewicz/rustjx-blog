import { useEffect, useMemo, useRef } from "react";

export function MarkdownProse({ bodyHtml, className }: { bodyHtml: string; className: string }) {
  const prose = useRef<HTMLDivElement>(null);
  const status = useRef<HTMLSpanElement>(null);
  // Don't replace the enhanced markup on re-renders unless the article changes.
  const markup = useMemo(() => ({ __html: bodyHtml }), [bodyHtml]);

  useEffect(() => {
    const root = prose.current;
    const announcement = status.current;
    const clipboard = navigator.clipboard;
    if (!root || !announcement || !clipboard?.writeText) return;

    const cleanups = Array.from(root.querySelectorAll<HTMLPreElement>("pre")).flatMap(pre => {
      const code = pre.querySelector(":scope > code");
      if (!code) return [];

      const block = document.createElement("div");
      block.className = "code-block";
      const button = document.createElement("button");
      button.type = "button";
      button.className = "code-copy";
      button.textContent = "Copy";
      button.setAttribute("aria-label", "Copy code");
      pre.replaceWith(block);
      block.append(pre, button);

      let reset: number | undefined;
      button.onclick = async () => {
        announcement.textContent = "";
        let copied = false;
        try {
          await clipboard.writeText(code.textContent ?? "");
          copied = true;
        } catch {
          // Clipboard permissions can still be denied in a secure context.
        }
        if (!button.isConnected) return;
        button.textContent = copied ? "Copied!" : "Copy failed";
        announcement.textContent = copied ? "Code copied to clipboard." : "Could not copy code.";
        window.clearTimeout(reset);
        reset = window.setTimeout(() => { button.textContent = "Copy"; }, 2000);
      };
      return [() => {
        window.clearTimeout(reset);
        block.replaceWith(pre);
      }];
    });
    return () => { cleanups.forEach(cleanup => cleanup()); };
  }, [bodyHtml]);

  return <>
    <div ref={prose} className={`markdown-prose ${className}`} dangerouslySetInnerHTML={markup}/>
    <span ref={status} className="sr-only" role="status"/>
  </>;
}
