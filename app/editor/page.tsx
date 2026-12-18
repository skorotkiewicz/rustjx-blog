import { Icon, NoteDate, Pagination, type Archive, type Article } from "../components/common";

type Props = { enabled: boolean; signedIn: boolean; csrf: string; topics: { name: string; notes: number }[]; archive: Archive | null; post: Article | null; notice: string | null; topicNotice: string | null; featuredSlug: string | null; defaultAuthor: string };

export default function Editor({ enabled, signedIn, csrf, topics, archive, post, notice, topicNotice, featuredSlug, defaultAuthor }: Props) {
  const isFeatured = post !== null && post.slug === featuredSlug;
  return <section className="reading editor-page">
    <header className="editor-header">
      <div><p className="eyebrow"><span/> Journal workspace</p><h1>{post ? "Edit note" : "Editor"}</h1></div>
      {signedIn && <form action="/api/editor/logout" method="post"><input type="hidden" name="csrf" value={csrf}/><button className="button button-outline" type="submit">Sign out</button></form>}
    </header>
    {notice && <p className="notice" role="status">{notice}</p>}
    {!enabled ? <p className="notice">Publishing is disabled. To enable it, set <code>BLOG_EDITOR_PASSWORD</code> before starting the server.</p> : !signedIn ?
      <form className="form-panel login-form" action="/api/editor/login" method="post">
        <input type="hidden" name="csrf" value={csrf}/>
        <h2>Sign in</h2><p>Use the editor password to publish notes and moderate discussions.</p>
        <label htmlFor="editor-password">Editor password</label><input id="editor-password" name="password" type="password" autoComplete="current-password" required/>
        <button className="button" type="submit">Sign in <Icon name="arrow" size={17}/></button>
      </form> : <>
      {post ? <a className="text-link back-link" href="/editor"><Icon name="back" size={17}/> All notes in editor</a> : <section id="topics" className="editor-topics" aria-labelledby="topics-title">
        <h2 id="topics-title">Topics</h2>
        <p className="quiet">Move any assigned notes to another topic before removing it.</p>
        <ul className="topic-manager" aria-label="Topics">{topics.map(topic => <li key={topic.name}>
          <span>{topic.name}</span>
          <span className="quiet">{topic.notes} {topic.notes === 1 ? "note" : "notes"}</span>
          {topic.notes === 0 && topics.length > 1 && <form action="/api/editor/topics/remove" method="post">
            <input type="hidden" name="csrf" value={csrf}/>
            <input type="hidden" name="name" value={topic.name}/>
            <button type="submit" className="remove-topic" aria-label={`Remove ${topic.name}`}>Remove</button>
          </form>}
        </li>)}</ul>
        {topicNotice && <p className="notice" role="status">{topicNotice}</p>}
        <form action="/api/editor/topics" method="post" className="topic-form">
          <input type="hidden" name="csrf" value={csrf}/>
          <label htmlFor="topic-name" className="sr-only">New topic name</label>
          <input id="topic-name" name="name" placeholder="New topic name" maxLength={40} required/>
          <button type="submit" className="button button-outline">Add topic</button>
        </form>
      </section>}
      {post && <section className="editor-feature" aria-labelledby="feature-settings">
        <div><h2 id="feature-settings">Homepage feature</h2><p className="quiet">{isFeatured ? "This note is featured on the homepage." : "Featuring this note replaces the current featured note, if there is one."}</p></div>
        <form action={`/api/editor/posts/${post.slug}/feature`} method="post">
          <input type="hidden" name="csrf" value={csrf}/>
          <input type="hidden" name="featured" value={String(!isFeatured)}/>
          <button type="submit" className="button button-outline">{isFeatured ? "Remove feature" : "Feature on homepage"}</button>
        </form>
      </section>}
      <form className="form-panel edit-form" action={post ? `/api/editor/posts/${post.slug}/edit` : "/api/editor/publish"} method="post">
        <input type="hidden" name="csrf" value={csrf}/>
        <h2>{post ? "Note details" : "Write a note"}</h2>
        <label htmlFor="post-title">Title</label><input id="post-title" name="title" defaultValue={post?.title} maxLength={120} required/>
        <label htmlFor="post-excerpt">Summary (optional)</label><textarea id="post-excerpt" name="excerpt" defaultValue={post?.excerpt} rows={2} maxLength={320}/>
        <div className="form-row">
          <div><label htmlFor="post-author">Author</label><input id="post-author" name="author" defaultValue={post?.author ?? defaultAuthor} placeholder="Your name" maxLength={60} required/></div>
          <div><label htmlFor="post-topic">Topic</label><select id="post-topic" name="topic" defaultValue={post?.topic || topics[0]?.name}>{topics.map(topic => <option key={topic.name} value={topic.name}>{topic.name}</option>)}</select></div>
        </div>
        <label htmlFor="post-body">Body</label>
        <p className="field-help" id="body-help">Write in Markdown.</p>
        <textarea id="post-body" name="body" defaultValue={post?.body} rows={12} maxLength={20000} aria-describedby="body-help" required/>
        <details className="markdown-help">
          <summary>Markdown help</summary>
          <p>For syntax highlighting, add a language after the opening backticks.</p>
          <pre><code>{"```rust\nfn main() {}\n```"}</code></pre>
        </details>
        <button className="button" type="submit">{post ? "Save changes" : "Publish note"} <Icon name="arrow" size={17}/></button>
      </form>
      {archive && <section className="published-list" aria-labelledby="published">
        <h2 id="published">Published notes</h2>
        <p className="quiet published-help">Open a note in the editor to feature it on the homepage.</p>
        {archive.notes.length === 0 ? <p className="quiet">Nothing published yet.</p> : <ul>{archive.notes.map(note => <li key={note.slug}>
          <div><a href={`/blog/${note.slug}`} data-rustjx-link>{note.title}</a><span className="quiet"><NoteDate value={note.published_at}/>{note.slug === featuredSlug && " · Featured"}</span></div><a className="text-link" href={`/editor?post=${note.slug}`} aria-label={`Edit ${note.title}`}>Edit <Icon name="arrow" size={17}/></a>
        </li>)}</ul>}
        <Pagination page={archive.page} pages={archive.pages} href={p => `/editor?page=${p}#published`}/>
      </section>}
      {post && <details className="danger-panel"><summary>Delete this note</summary><p>This permanently removes the note, its comments, and their votes.</p>
        <form action={`/api/editor/posts/${post.slug}/delete`} method="post"><input type="hidden" name="csrf" value={csrf}/><button className="danger-button" type="submit">Permanently delete note</button></form>
      </details>}
    </>}
  </section>;
}
