import { isValidElement, type ReactNode } from "react";
import { Icon, type Site } from "./components/common";

type Mode = Site["color_mode"];

function ModeSwitch({ selected }: { selected: Mode }) {
  function remember(mode: Mode) {
    const secure = location.protocol === "https:" ? "; Secure" : "";
    document.cookie = `margin_theme=${mode}; Path=/; Max-Age=${mode === "auto" ? 0 : 31536000}; SameSite=Lax${secure}`;
  }
  return <div className="mode-switch" role="radiogroup" aria-label="Color mode">
    {([ ["auto", "system", "Use system theme"], ["light", "sun", "Light mode"], ["dark", "moon", "Dark mode"] ] as const).map(([mode, icon, label]) =>
      <label key={mode} title={label}>
        <input className="sr-only" type="radio" name="reader-mode" value={mode} aria-label={label}
          defaultChecked={selected === mode} onChange={() => remember(mode)}/>
        <Icon name={icon} size={16}/>
      </label>
    )}
  </div>;
}

export default function Layout({ children }: { children: ReactNode }) {
  // RustJX passes page props to the child, not to the layout. 404s have no props.
  const props = isValidElement<{ site?: Site; readerMode?: Mode; signedIn?: boolean; canEdit?: boolean }>(children) ? children.props : undefined;
  const brand = props?.site?.branding;
  const mode = props?.site?.color_mode;
  const signedIn = props?.signedIn ?? props?.canEdit ?? false;
  const wordmark = <a className="wordmark" href="/" data-rustjx-link>
    {brand?.mark && <span className="wordmark-icon" aria-hidden="true">{brand.mark}</span>}
    {brand?.name ?? "Home"}
  </a>;
  return <div className="site" data-accent={brand?.accent} data-mode={mode}>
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
          {mode === "auto" && <ModeSwitch selected={props?.readerMode ?? "auto"}/>}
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
