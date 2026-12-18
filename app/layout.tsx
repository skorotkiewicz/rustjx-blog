import { useEffect, useRef, type ReactNode } from "react";
import { Icon } from "./components/common";

function HeaderSearch() {
  const disclosure = useRef<HTMLDetailsElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const trigger = useRef<HTMLElement>(null);

  useEffect(() => {
    function closeOutside(event: PointerEvent) {
      const details = disclosure.current;
      if (details?.open && event.target instanceof Node && !details.contains(event.target)) {
        details.open = false;
      }
    }
    document.addEventListener("pointerdown", closeOutside);
    return () => document.removeEventListener("pointerdown", closeOutside);
  }, []);

  return <details className="nav-search" ref={disclosure}
    onToggle={event => { if (event.currentTarget.open) input.current?.focus(); }}
    onKeyDown={event => {
      if (event.key === "Escape" && event.currentTarget.open) {
        event.preventDefault();
        event.currentTarget.open = false;
        trigger.current?.focus();
      }
    }}>
    <summary ref={trigger} aria-label="Search notes" title="Search"><Icon name="search" size={18}/></summary>
    <div className="header-search-panel">
      <form className="header-search-form" action="/blog#notes" method="get" role="search" aria-label="Quick search">
        <label htmlFor="header-search-input" className="sr-only">Search notes</label>
        <input id="header-search-input" name="q" type="search" placeholder="Search notes…" maxLength={100} ref={input} required/>
        <button type="submit" aria-label="Submit search" title="Search"><Icon name="arrow" size={17}/></button>
      </form>
    </div>
  </details>;
}

export default function Layout({ children }: { children: ReactNode }) {
  return <>
    <a className="skip-link" href="#content">Skip to content</a>
    <header className="site-header">
      <div className="shell header-inner">
        <a className="wordmark" href="/" data-rustjx-link><span className="wordmark-icon" aria-hidden="true">&gt;_</span> Margin Notes</a>
        <nav className="site-nav" aria-label="Main">
          <a href="/" data-rustjx-link>Journal</a>
          <a href="/blog" data-rustjx-link>Archive</a>
          <HeaderSearch/>
        </nav>
      </div>
    </header>
    <main id="content" tabIndex={-1}>{children}</main>
    <footer className="site-footer">
      <div className="shell footer-inner">
        <div><a className="wordmark" href="/" data-rustjx-link><span className="wordmark-icon" aria-hidden="true">&gt;_</span> Margin Notes</a><p>Built with RustJX and SQLite.</p></div>
        <nav aria-label="Footer"><a href="/blog" data-rustjx-link>Archive</a><a href="/editor" data-rustjx-link>Editor</a></nav>
      </div>
    </footer>
  </>;
}
