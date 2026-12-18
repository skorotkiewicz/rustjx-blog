import { Art } from "./art";
import { Icon, NoteMeta, Pagination, queryString, type Archive, type Note } from "./common";

export type ArchiveProps = { archive: Archive; home: boolean; topics: string[] };

function Featured({ note }: { note: Note }) {
  return <section className="featured" aria-labelledby="feature-title">
    <div className="feature-copy">
      <p className="eyebrow"><span/> Featured essay</p>
      <h1 id="feature-title">{note.title}</h1>
      <p className="feature-deck">{note.excerpt}</p>
      <NoteMeta note={note} author/>
      <a className="button" href={`/blog/${note.slug}`} data-rustjx-link>Read the essay <Icon name="arrow" size={18}/></a>
    </div>
    <figure className="feature-figure">
      <Art variant={note.art} className="feature-art"/>
      <figcaption><span>THE FIELD JOURNAL</span><span>FIG. 01 / MORNING HILLS</span></figcaption>
    </figure>
  </section>;
}

function NoteCard({ note }: { note: Note }) {
  return <article className="note-card">
    <a className="card-link" href={`/blog/${note.slug}`} data-rustjx-link>
      <div className="card-image"><Art variant={note.art}/></div>
      <div className="card-copy">
        <p className="card-category">{note.topic}</p>
        <h3>{note.title}</h3>
        <p className="card-deck">{note.excerpt}</p>
        <div className="card-bottom"><NoteMeta note={note}/><span className="card-arrow"><Icon name="external" size={17}/></span></div>
      </div>
    </a>
  </article>;
}

export default function Journal({ archive, home, topics }: ArchiveProps) {
  const { feature, notes, topic, q, sort, page, pages, count } = archive;
  const root = home ? "/" : "/blog";
  const link = (updates: Record<string, string | number>) => `${root}?${queryString({ topic, q, sort: sort === "latest" ? "" : sort, ...updates })}#notes`;
  return <div className="shell journal">
    {feature ? <Featured note={feature}/> : <header className="archive-intro">
      <p className="eyebrow"><span/> {home ? "An independent journal" : "From the journal"}</p>
      <h1>{home && !q && !topic ? "Margin Notes" : "The archive"}</h1>
      <p>Essays on life, craft, culture, and the internet.</p>
    </header>}
    <section className="notes-section" id="notes" aria-labelledby="notes-title">
      <div className="section-title">
        <div>
          <p className="eyebrow"><span/> {q ? "Archive search" : "The notebook"}</p>
          <h2 id="notes-title">{q ? "Search results" : topic || (sort === "top" ? "Top notes" : "Latest notes")}</h2>
        </div>
        {home && feature && <a className="text-link archive-link" href="/blog" data-rustjx-link>View archive <Icon name="arrow" size={17}/></a>}
        {!home && <span className="result-count">{count} {count === 1 ? "note" : "notes"}</span>}
      </div>
      <div className="archive-controls">
        <nav className="topic-list" aria-label="Filter by topic">
          {["", ...topics].map(t => <a key={t} href={link({ topic: t })} aria-current={t === topic ? "true" : undefined}>{t || "All notes"}</a>)}
        </nav>
        <form className="search-form" action={`${root}#notes`} method="get" role="search" id="search">
          {topic && <input type="hidden" name="topic" value={topic}/>}
          {sort === "top" && <input type="hidden" name="sort" value={sort}/>}
          <label className="sr-only" htmlFor="search-input">Search notes</label>
          <input id="search-input" type="search" name="q" placeholder="Search notes…" defaultValue={q} maxLength={100}/>
          <button type="submit" aria-label="Search notes" title="Search"><Icon name="search" size={18}/></button>
        </form>
      </div>
      {(q || !home || sort === "top") && <div className="archive-sort">
        <span>{q ? <>{count} {count === 1 ? "result" : "results"} for “{q}” <a href={link({ q: "" })}>Clear search</a></> : ""}</span>
        <nav aria-label="Sort notes"><a aria-current={sort === "latest" ? "true" : undefined} href={link({ sort: "" })}>Latest</a><a aria-current={sort === "top" ? "true" : undefined} href={link({ sort: "top" })}>Top voted</a></nav>
      </div>}
      {notes.length ? <div className="note-grid">{notes.map(note => <NoteCard key={note.slug} note={note}/>)}</div> : <div className="empty-state">
        <h3>No notes found</h3>
        <p>{q ? "Try a different search or browse all notes." : topic ? "There aren’t any notes on this topic yet." : "Check back when the next note is published."}</p>
        {(topic || q) && <a className="text-link" href={`${root}#notes`}>Clear filters <Icon name="arrow" size={17}/></a>}
      </div>}
      <Pagination page={page} pages={pages} href={p => link({ page: p })}/>
    </section>
  </div>;
}
