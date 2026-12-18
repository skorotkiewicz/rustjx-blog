import { Icon, NoteDate, NoteMeta, Pagination, queryString, type Archive, type Note, type Site } from "./common";

export type ArchiveProps = { archive: Archive; home: boolean; topics: string[]; site: Site };

function Featured({ note, label }: { note: Note; label: string }) {
  return <section className="pinned" aria-labelledby="feature-title">
    <div className="pinned-body">
      <div>
        <p className="eyebrow"><span/> Featured · {note.topic}</p>
        <h2 id="feature-title"><a href={`/blog/${note.slug}`} data-rustjx-link>{note.title}</a></h2>
        {note.excerpt && <p className="pinned-deck">{note.excerpt}</p>}
        <NoteMeta note={note} author/>
      </div>
      <a className="text-link" href={`/blog/${note.slug}`} data-rustjx-link>{label} <Icon name="arrow" size={17}/></a>
    </div>
  </section>;
}

function NoteRow({ note, votes }: { note: Note; votes: boolean }) {
  return <li className="note-row">
    <a className="row-link" href={`/blog/${note.slug}`} data-rustjx-link>
      <div className="row-date"><NoteDate value={note.published_at} iso/></div>
      <div className="row-copy"><h3>{note.title}</h3></div>
      <div className="row-tail">
        {votes && <span className="row-stat"><Icon name="up" size={15}/><span className="sr-only">Score: </span>{note.score}</span>}
        <span className="row-stat"><Icon name="comment" size={15}/><span className="sr-only">Comments: </span>{note.comment_count}</span>
      </div>
    </a>
  </li>;
}

export default function Journal({ archive, home, topics, site }: ArchiveProps) {
  const brand = site.branding;
  const intro = home ? brand.intro : brand.archive_intro;
  const { feature, notes, topic, q, sort, page, pages, count } = archive;
  const root = home ? "/" : "/blog";
  const link = (updates: Record<string, string | number>) => {
    const query = queryString({ topic, q, sort: sort === "latest" ? "" : sort, ...updates });
    return `${root}${query ? `?${query}` : ""}#notes`;
  };
  return <div className="shell journal">
    <header className={home ? "journal-intro" : "archive-intro"}>
      <h1>{home ? brand.name : brand.archive_title}{home && <span className="cursor" aria-hidden="true"/>}</h1>
      {intro && <p>{intro}</p>}
    </header>
    {feature && <Featured note={feature} label={brand.feature_link}/>}
    <section className="notes-section" id="notes" aria-labelledby="notes-title">
      <div className="section-title">
        <h2 id="notes-title"><span className="section-mark" aria-hidden="true">//</span> {q ? "Search results" : topic || (sort === "top" ? "Top notes" : "Latest notes")}</h2>
        <span className="result-count">{count} {count === 1 ? "note" : "notes"}</span>
      </div>
      <div className="archive-controls">
        <nav className="topic-list" aria-label="Filter by topic">
          {["", ...topics].map(t => <a key={t} href={link({ topic: t })} aria-current={t === topic ? "true" : undefined}>{t ? `#${t}` : "All notes"}</a>)}
        </nav>
        {!home && <form className="archive-search-form" action="/blog#notes" method="get" role="search">
          {topic && <input type="hidden" name="topic" value={topic}/>}
          {sort === "top" && <input type="hidden" name="sort" value={sort}/>}
          <label htmlFor="archive-search-input" className="sr-only">Search notes</label>
          <input id="archive-search-input" name="q" type="search" placeholder="Search notes…" defaultValue={q} maxLength={100}/>
          <button type="submit" aria-label="Search notes" title="Search"><Icon name="search" size={17}/></button>
        </form>}
      </div>
      <div className="archive-sort">
        <span>{q ? <>Matching “{q}” <a href={link({ q: "" })}>Clear search</a></> : ""}</span>
        {site.post_votes && <nav aria-label="Sort notes"><a aria-current={sort === "latest" ? "true" : undefined} href={link({ sort: "" })}>Latest</a><a aria-current={sort === "top" ? "true" : undefined} href={link({ sort: "top" })}>Top voted</a></nav>}
      </div>
      {notes.length ? <ul className="note-list">{notes.map(note => <NoteRow key={note.slug} note={note} votes={site.post_votes}/>)}</ul> : <div className="empty-state">
        <h3>No notes found</h3>
        <p>{q ? "Try a different search or browse all notes." : topic ? "There aren’t any notes on this topic yet." : "Check back when the next note is published."}</p>
        {(topic || q) && <a className="text-link" href={`${root}#notes`}>Clear filters <Icon name="arrow" size={17}/></a>}
      </div>}
      <Pagination page={page} pages={pages} href={p => link({ page: p })}/>
    </section>
  </div>;
}
