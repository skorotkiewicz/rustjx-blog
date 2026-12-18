import { artNames } from "../components/art";
import { Icon, NoteDate, Pagination, type Archive, type Article } from "../components/common";

type Props = { enabled: boolean; signedIn: boolean; csrf: string; topics: string[]; archive: Archive | null; post: Article | null; notice: string | null };

export default function Editor({ enabled, signedIn, csrf, topics, archive, post, notice }: Props) {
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
      {post && <a className="text-link back-link" href="/editor"><Icon name="back" size={17}/> All notes in editor</a>}
      <form className="form-panel edit-form" action={post ? `/api/editor/posts/${post.slug}/edit` : "/api/editor/publish"} method="post">
        <input type="hidden" name="csrf" value={csrf}/>
        <h2>{post ? "Note details" : "Write a note"}</h2>
        <label htmlFor="post-title">Title</label><input id="post-title" name="title" defaultValue={post?.title} maxLength={120} required/>
        <label htmlFor="post-excerpt">Summary</label><textarea id="post-excerpt" name="excerpt" defaultValue={post?.excerpt} rows={2} maxLength={320} required/>
        <div className="form-row">
          <div><label htmlFor="post-author">Author</label><input id="post-author" name="author" defaultValue={post?.author || "Ellis Reed"} maxLength={60} required/></div>
          <div><label htmlFor="post-topic">Topic</label><select id="post-topic" name="topic" defaultValue={post?.topic || topics[0]}>{topics.map(topic => <option key={topic}>{topic}</option>)}</select></div>
          <div><label htmlFor="post-art">Illustration</label><select id="post-art" name="art" defaultValue={post?.art ?? 0}>{artNames.map((name, id) => <option key={name} value={id}>{name}</option>)}</select></div>
        </div>
        <label htmlFor="post-body">Body</label><p className="field-help" id="body-help">Separate paragraphs with a blank line. Use <code>## Heading</code> on its own for a section heading.</p>
        <textarea id="post-body" name="body" defaultValue={post?.body} rows={12} maxLength={20000} aria-describedby="body-help" required/>
        <button className="button" type="submit">{post ? "Save changes" : "Publish note"} <Icon name="arrow" size={17}/></button>
      </form>
      {archive && <section className="published-list" aria-labelledby="published">
        <h2 id="published">Published notes</h2>
        {archive.notes.length === 0 ? <p className="quiet">Nothing published yet.</p> : <ul>{archive.notes.map(note => <li key={note.slug}>
          <div><a href={`/blog/${note.slug}`} data-rustjx-link>{note.title}</a><NoteDate value={note.published_at}/></div><a className="text-link" href={`/editor?post=${note.slug}`} aria-label={`Edit ${note.title}`}>Edit <Icon name="arrow" size={17}/></a>
        </li>)}</ul>}
        <Pagination page={archive.page} pages={archive.pages} href={p => `/editor?page=${p}#published`}/>
      </section>}
      {post && <details className="danger-panel"><summary>Delete this note</summary><p>This permanently removes the note, its comments, and their votes.</p>
        <form action={`/api/editor/posts/${post.slug}/delete`} method="post"><input type="hidden" name="csrf" value={csrf}/><button className="danger-button" type="submit">Permanently delete note</button></form>
      </details>}
    </>}
  </section>;
}
