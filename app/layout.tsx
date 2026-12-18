import type { ReactNode } from "react";
import { Icon } from "./components/common";

export default function Layout({ children }: { children: ReactNode }) {
  return <>
    <a className="skip-link" href="#content">Skip to content</a>
    <header className="site-header">
      <div className="shell header-inner">
        <a className="wordmark" href="/" data-rustjx-link><span className="wordmark-icon" aria-hidden="true">&gt;_</span> Margin Notes</a>
        <nav className="site-nav" aria-label="Main">
          <a href="/" data-rustjx-link>Journal</a>
          <a href="/blog" data-rustjx-link>Archive</a>
          <a className="nav-search" href="/blog#archive-search-input" aria-label="Search the archive" title="Search the archive"><Icon name="search" size={18}/></a>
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
