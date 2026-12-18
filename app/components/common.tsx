import type { ReactNode } from "react";

export type Note = {
  slug: string; title: string; excerpt: string; author: string; topic: string;
  published_at: string; minutes: number; score: number; comment_count: number;
};
export type Article = Note & { body: string; vote: number };
export type Comment = {
  id: number; author: string; bodyHtml?: string; created_at: string; score: number; vote: number;
  deleted: boolean; can_reply: boolean; replies: Comment[];
};
export type Archive = {
  notes: Note[]; feature: Note | null; topic: string; q: string; sort: "top" | "latest";
  page: number; pages: number; count: number;
};

type IconName = "arrow" | "back" | "search" | "up" | "down" | "comment" | "external" | "edit" | "person" | "reply" | "system" | "sun" | "moon";
export function Icon({ name, size = 18 }: { name: IconName; size?: number }) {
  const paths: Record<IconName, ReactNode> = {
    arrow: <path d="M3.5 12h16.3m-6-6 6 6-6 6"/>,
    back: <path d="M20.5 12H4.2m6 6-6-6 6-6"/>,
    system: <><rect x="3" y="4" width="18" height="13" rx="2"/><path d="M12 17v4m-4 0h8"/></>,
    sun: <><circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5"/></>,
    moon: <path d="M20.5 14a9 9 0 0 1-10.5-10.5A9 9 0 1 0 20.5 14Z"/>,
    search: <><circle cx="10.8" cy="10.8" r="5.8"/><path d="m15.3 15.3 4.2 4.2"/></>,
    up: <path d="M12 19V5m-6 6 6-6 6 6"/>,
    down: <path d="M12 5v14m-6-6 6 6 6-6"/>,
    comment: <path d="M5.5 4.7h13a2 2 0 0 1 2 2v8.5a2 2 0 0 1-2 2H11l-5 3.3v-3.3h-.5a2 2 0 0 1-2-2V6.7a2 2 0 0 1 2-2Z"/>,
    edit: <path d="m15 5 4 4M4 20l5-1L21 7a2.83 2.83 0 0 0-4-4L5 15Z"/>,
    reply: <path d="M10 5 4 11l6 6M4 11h10a6 6 0 0 1 6 6v2"/>,
    person: <><circle cx="12" cy="8" r="3.5"/><path d="M5 20v-1a7 5 0 0 1 14 0v1"/></>,
    external: <path d="M6 18 18 6M8 6h10v10"/>,
  };
  return <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">{paths[name]}</svg>;
}

export function shortDate(value: string) {
  const [year, month, day] = value.slice(0, 10).split("-");
  const months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
  return `${months[Number(month) - 1]} ${Number(day)}, ${year}`;
}

export function NoteDate({ value, iso = false }: { value: string; iso?: boolean }) {
  return <time dateTime={value}>{iso ? value.slice(0, 10) : shortDate(value)}</time>;
}

export function NoteMeta({ note, author = false }: { note: Note; author?: boolean }) {
  return <div className="note-meta">{author && <><span>{note.author}</span><b aria-hidden="true">·</b></>}<NoteDate value={note.published_at}/><b aria-hidden="true">·</b><span>{note.minutes} min read</span></div>;
}

export function Pagination({ page, pages, href }: { page: number; pages: number; href: (page: number) => string }) {
  if (pages <= 1) return null;
  return <nav className="pagination" aria-label="Pagination">
    {page > 1 ? <a href={href(page - 1)} rel="prev"><Icon name="back" size={17}/> Previous</a> : <span/>}
    <span>Page {page} of {pages}</span>
    {page < pages ? <a href={href(page + 1)} rel="next">Next <Icon name="arrow" size={17}/></a> : <span/>}
  </nav>;
}

export function queryString(values: Record<string, string | number>) {
  return Object.entries(values).filter(([, value]) => value !== "").map(([key, value]) => `${encodeURIComponent(key)}=${encodeURIComponent(String(value))}`).join("&");
}

export type Site = {
  color_mode: "auto" | "light" | "dark";
  branding: {
    name: string; mark: string; tagline: string; description: string;
    home_label: string; archive_label: string; intro: string; archive_title: string;
    archive_intro: string; feature_link: string; discussion_label: string; discussion_heading: string;
    comment_prompt: string; footer: string; accent: string;
  };
  notes_per_page: number; threads_per_page: number; reply_depth: number;
  comments_open: boolean; post_votes: boolean; comment_votes: boolean;
};

export function Login({ enabled, csrf, admin = false }: { enabled: boolean; csrf: string; admin?: boolean }) {
  if (!enabled) return <p className="notice">Publishing and site settings are disabled. Set <code>BLOG_EDITOR_PASSWORD</code> to a strong password of at least 16 characters before starting the server.</p>;
  return <form className="form-panel login-form" action="/api/editor/login" method="post">
    <input type="hidden" name="csrf" value={csrf}/>
    {admin && <input type="hidden" name="destination" value="admin"/>}
    <h2>Sign in</h2><p>Use the editor password to manage site settings, notes and discussions.</p>
    <label htmlFor="editor-password">Editor password</label><input id="editor-password" name="password" type="password" autoComplete="current-password" required/>
    <button className="button" type="submit">Sign in <Icon name="arrow" size={17}/></button>
  </form>;
}

export function Logout({ csrf }: { csrf: string }) {
  return <form action="/api/editor/logout" method="post"><input type="hidden" name="csrf" value={csrf}/><button className="button button-outline" type="submit">Sign out</button></form>;
}
