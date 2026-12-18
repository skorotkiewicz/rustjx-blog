import type { ReactNode } from "react";

export type Note = {
  slug: string; title: string; excerpt: string; author: string; topic: string;
  art: number; published_at: string; minutes: number; score: number; comment_count: number;
};
export type Article = Note & { body: string; vote: number };
export type Comment = { id: number; author: string; body: string; created_at: string; score: number; vote: number };
export type Archive = {
  notes: Note[]; feature: Note | null; topic: string; q: string; sort: "top" | "latest";
  page: number; pages: number; count: number;
};

type IconName = "book" | "arrow" | "back" | "search" | "up" | "down" | "comment" | "chevron" | "external";
export function Icon({ name, size = 18 }: { name: IconName; size?: number }) {
  const paths: Record<IconName, ReactNode> = {
    book: <><path d="M12 5.3c-2.7-2-6.2-2.5-9-1.6v14.8c3-1 6.4-.5 9 1.5 2.6-2 6-2.5 9-1.5V3.7c-2.8-.9-6.3-.4-9 1.6Z"/><path d="M12 5.5V20m-6-12.5c1.2-.1 2.2.1 3 .6m-3 3.2c1.2-.1 2.2.1 3 .6"/></>,
    arrow: <path d="M3.5 12h16.3m-6-6 6 6-6 6"/>,
    back: <path d="M20.5 12H4.2m6 6-6-6 6-6"/>,
    search: <><circle cx="10.8" cy="10.8" r="5.8"/><path d="m15.3 15.3 4.2 4.2"/></>,
    up: <path d="M12 19V5m-6 6 6-6 6 6"/>,
    down: <path d="M12 5v14m-6-6 6 6 6-6"/>,
    comment: <path d="M5.5 4.7h13a2 2 0 0 1 2 2v8.5a2 2 0 0 1-2 2H11l-5 3.3v-3.3h-.5a2 2 0 0 1-2-2V6.7a2 2 0 0 1 2-2Z"/>,
    chevron: <path d="m6 9 6 6 6-6"/>,
    external: <path d="M6 18 18 6M8 6h10v10"/>,
  };
  return <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">{paths[name]}</svg>;
}

export function shortDate(value: string) {
  const [year, month, day] = value.slice(0, 10).split("-");
  const months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
  return `${months[Number(month) - 1]} ${Number(day)}, ${year}`;
}

export function NoteDate({ value }: { value: string }) {
  return <time dateTime={value}>{shortDate(value)}</time>;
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
