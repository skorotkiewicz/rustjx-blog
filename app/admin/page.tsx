import { Icon, Login, Logout, type Site } from "../components/common";

type Props = {
  site: Site; enabled: boolean; signedIn: boolean; csrf: string;
  defaultAuthor: string | null; notice: string | null;
  topics: { name: string; notes: number }[]; topicNotice: string | null;
};

function Field({ name, label, value, max, required, rows, hint }: {
  name: keyof Site["branding"] | "default_author"; label: string; value: string;
  max: number; required?: boolean; rows?: number; hint?: string;
}) {
  const props = { name, id: name, defaultValue: value, maxLength: max, required,
    "aria-describedby": hint ? `${name}-help` : undefined };
  return <div>
    <label htmlFor={name}>{label}{!required && <span>Optional</span>}</label>
    {rows ? <textarea {...props} rows={rows}/> : <input {...props} pattern={required ? ".*\\S.*" : undefined}/>}
    {hint && <p className="field-help" id={`${name}-help`}>{hint}</p>}
  </div>;
}

function Permission({ name, label, enabled }: {
  name: "comments_open" | "post_votes" | "comment_votes"; label: string; enabled: boolean;
}) {
  return <div className="permission">
    <label htmlFor={name}>{label}</label>
    <select name={name} id={name} defaultValue={String(enabled)}>
      <option value="true">Allow</option><option value="false">Disable</option>
    </select>
  </div>;
}

export default function Admin({ site, enabled, signedIn, csrf, defaultAuthor, notice, topics, topicNotice }: Props) {
  const b = site.branding;
  return <section className={`editor-page ${signedIn ? "admin-page" : "reading"}`}>
    <header className="editor-header">
      <div><p className="eyebrow">Admin panel</p><h1>Site settings</h1></div>
      {signedIn && <Logout csrf={csrf}/>}
    </header>
    {notice && <p className="notice" role="status">{notice}</p>}
    {!signedIn ? <Login enabled={enabled} csrf={csrf} admin/> : <div className="admin-grid">
      <aside>
        <nav aria-label="Site settings">
          <a href="#identity">Site &amp; search</a>
          <a href="#appearance">Appearance</a>
          <a href="#pages">Homepage &amp; archive</a>
          <a href="#discussion">Discussion</a>
          <a href="#topics">Topics</a>
        </nav>
        <nav aria-label="Manage content">
          <a href="/editor#write">Write a note <Icon name="external" size={14}/></a>
          <a href="/editor#published">Published notes <Icon name="external" size={14}/></a>
        </nav>
      </aside>
      <form className="form-panel settings-form" method="post" action="/api/admin/settings">
        <input type="hidden" name="csrf" value={csrf}/>
        <section id="identity">
          <h2>Site &amp; search</h2>
          <Field name="name" label="Site name" value={b.name} max={60} required hint="Shown in the header, footer, homepage heading and page titles."/>
          <Field name="tagline" label="Tagline" value={b.tagline} max={100} hint="Follows the site name in the homepage browser tab."/>
          <Field name="description" label="Meta description" value={b.description} max={320} rows={3} hint="Search engines may show this for your homepage and archive. Set the visible introductions below."/>
          <Field name="default_author" label="Default author" value={defaultAuthor ?? ""} max={60} hint="Prefills the next note. Publishing remembers the latest byline."/>
        </section>
        <section id="appearance">
          <h2>Appearance</h2>
          <Field name="mark" label="Logo text" value={b.mark} max={6} hint="Up to six characters before the site name. Leave blank for no logo."/>
          <label htmlFor="color_mode">Color mode</label>
          <select id="color_mode" name="color_mode" defaultValue={site.color_mode} aria-describedby="color-mode-help">
            <option value="auto">Let readers choose (system by default)</option>
            <option value="light">Light only</option>
            <option value="dark">Dark only</option>
          </select>
          <p className="field-help" id="color-mode-help">Locking the site to one mode hides the switch without erasing reader preferences.</p>
          <fieldset className="swatches">
            <legend>Accent color</legend>
            {["blue", "green", "plum", "rust"].map(color => <label key={color} data-accent={color}>
              <input type="radio" name="accent" value={color} defaultChecked={b.accent === color} required/>{color}
            </label>)}
          </fieldset>
          <div className="form-row">
            <Field name="home_label" label="Home link" value={b.home_label} max={24} required/>
            <Field name="archive_label" label="Archive link" value={b.archive_label} max={24} required/>
          </div>
          <Field name="footer" label="Footer text" value={b.footer} max={200} rows={2}/>
        </section>
        <section id="pages">
          <h2>Homepage &amp; archive</h2>
          <Field name="intro" label="Homepage introduction" value={b.intro} max={500} rows={3}/>
          <Field name="feature_link" label="Featured note link" value={b.feature_link} max={60} required hint="Choose which note to feature from Published notes in the editor."/>
          <Field name="archive_title" label="Archive heading" value={b.archive_title} max={100} required/>
          <Field name="archive_intro" label="Archive introduction" value={b.archive_intro} max={500} rows={3}/>
          <label htmlFor="notes_per_page">Notes per page (1–50)</label>
          <input type="number" id="notes_per_page" name="notes_per_page" min={1} max={50} required defaultValue={site.notes_per_page}/>
        </section>
        <section id="discussion">
          <h2>Discussion</h2>
          <p>Disabling a feature keeps existing comments and votes. Comments stay visible even when closed.</p>
          <Permission name="comments_open" label="New comments and replies" enabled={site.comments_open}/>
          <Permission name="post_votes" label="Voting on notes" enabled={site.post_votes}/>
          <Permission name="comment_votes" label="Voting on comments" enabled={site.comment_votes}/>
          <div className="form-row">
            <div><label htmlFor="threads_per_page">Threads per page (1–50)</label>
              <input type="number" id="threads_per_page" name="threads_per_page" min={1} max={50} required defaultValue={site.threads_per_page}/></div>
            <div><label htmlFor="reply_depth">Reply levels (0–5)</label>
              <input type="number" id="reply_depth" name="reply_depth" min={0} max={5} required defaultValue={site.reply_depth}/></div>
          </div>
          <Field name="discussion_label" label="Small label above heading" value={b.discussion_label} max={60} hint="Leave blank to hide the label."/>
          <Field name="discussion_heading" label="Discussion heading" value={b.discussion_heading} max={60} hint="Leave blank to hide the heading. Comments stay visible."/>
          <Field name="comment_prompt" label="Comment placeholder" value={b.comment_prompt} max={160}/>
        </section>
        <div className="settings-actions">
          <button type="reset" className="button button-outline">Discard edits</button>
          <button className="button" type="submit">Save settings <Icon name="arrow" size={16}/></button>
        </div>
      </form>
      <section id="topics" className="admin-topics" aria-labelledby="topics-title">
        <h2 id="topics-title">Topics</h2>
        <p className="quiet">Topic changes take effect immediately and reload this page. Save other edits first.</p>
        <p className="quiet">Only unused topics can be removed. Keep at least one topic.</p>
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
          <input id="topic-name" name="name" placeholder="New topic name" maxLength={40} pattern=".*\S.*" required/>
          <button type="submit" className="button button-outline">Add topic</button>
        </form>
      </section>
    </div>}
  </section>;
}
