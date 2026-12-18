import { isValidElement, type ReactNode } from "react";
import { Icon, type Site } from "./components/common";

export default function Layout({ children }: { children: ReactNode }) {
  // RustJX passes page props to the child, not to the layout. 404s have no props.
  const props = isValidElement<{ site?: Site; signedIn?: boolean; canEdit?: boolean }>(children) ? children.props : undefined;
  const brand = props?.site?.branding;
  const signedIn = props?.signedIn ?? props?.canEdit ?? false;
  const wordmark = <a className="wordmark" href="/" data-rustjx-link>
    {brand?.mark && <span className="wordmark-icon" aria-hidden="true">{brand.mark}</span>}
    {brand?.name ?? "Home"}
  </a>;
  return <div className="site" data-accent={brand?.accent}>
    <a className="skip-link" href="#content">Skip to content</a>
    <header className="site-header">
      <div className="shell header-inner">
        {wordmark}
        <nav className="site-nav" aria-label="Main">
          {brand && <a href="/" data-rustjx-link>{brand.home_label}</a>}
          <a href="/blog" data-rustjx-link>{brand?.archive_label ?? "Archive"}</a>
          {signedIn && <>
            <a href="/editor" data-rustjx-link>Editor</a>
            <a href="/admin" data-rustjx-link>Admin</a>
          </>}
          <a className="nav-search" href="/blog#archive-search-input" aria-label="Search the archive" title="Search the archive"><Icon name="search" size={18}/></a>
        </nav>
      </div>
    </header>
    <main id="content" tabIndex={-1}>{children}</main>
    <footer className="site-footer">
      <div className="shell footer-inner">
        <div>{wordmark}{brand?.footer && <p>{brand.footer}</p>}</div>
        <nav aria-label="Footer">
          <a href="/blog" data-rustjx-link>{brand?.archive_label ?? "Archive"}</a>
          {!signedIn && <a href="/editor" data-rustjx-link>Panel</a>}
        </nav>
      </div>
    </footer>
  </div>;
}
