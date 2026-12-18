import { MarkdownProse } from "../../components/markdown-prose";
import { Icon, NoteDate, NoteMeta, Pagination, type Article, type Comment, type Site } from "../../components/common";

type Props = {
  site: Site;
  discussion: { article: Omit<Article, "body">; comments: Comment[]; page: number; pages: number };
  bodyHtml: string; csrf: string; canEdit: boolean; notice: string | null;
};

function Vote({ slug, csrf, vote, score, comment, page }: { slug: string; csrf: string; vote: number; score: number; comment?: number; page: number }) {
  return <form className="vote-control" action={`/api/blog/${slug}/vote`} method="post" aria-label={`Vote on ${comment ? "this comment" : "this post"}`}>
    <input type="hidden" name="csrf" value={csrf}/>
    <input type="hidden" name="page" value={page}/>
    {comment !== undefined && <input type="hidden" name="comment" value={comment}/>}
    <button name="value" value={vote === 1 ? 0 : 1} aria-pressed={vote === 1} aria-label={vote === 1 ? "Remove upvote" : "Upvote"} title={vote === 1 ? "Remove upvote" : "Upvote"}><Icon name="up" size={17}/></button>
    <span aria-label={`${score} points`}>{score}</span>
    <button name="value" value={vote === -1 ? 0 : -1} aria-pressed={vote === -1} aria-label={vote === -1 ? "Remove downvote" : "Downvote"} title={vote === -1 ? "Remove downvote" : "Downvote"}><Icon name="down" size={17}/></button>
  </form>;
}

function CommentForm({ slug, csrf, parent, prompt }: { slug: string; csrf: string; parent?: number; prompt?: string }) {
  const isReply = parent !== undefined;
  const key = isReply ? `reply-${parent}` : "comment";
  return <form className="composer" action={`/api/blog/${slug}/comments`} method="post">
    <input type="hidden" name="csrf" value={csrf}/>
    {isReply && <input type="hidden" name="parent" value={parent}/>}
    <label className="sr-only" htmlFor={`${key}-body`}>{isReply ? "Reply" : "Comment"}</label>
    <textarea id={`${key}-body`} name="body" placeholder={isReply ? "Write your reply…" : prompt || "Write a comment…"} rows={isReply ? 2 : 3} maxLength={1200} aria-describedby={`${key}-help`} required/>
    <p className="comment-help" id={`${key}-help`}>Markdown supported. Add a language to fenced code blocks for syntax highlighting.</p>
    <div className="composer-actions">
      <label className="composer-author">
        <Icon name="person" size={17}/><span className="sr-only">Your name</span>
        <input id={`${key}-author`} name="author" autoComplete="name" placeholder="Your name" required maxLength={60}/>
      </label>
      <button className="button" type="submit">{isReply ? "Post reply" : "Post comment"}</button>
    </div>
  </form>;
}

type ThreadProps = { votes: boolean; slug: string; csrf: string; canEdit: boolean; page: number; comment: Comment };

function CommentThread({ comment, ...context }: ThreadProps) {
  const { slug, csrf, canEdit, page } = context;
  return <li className="comment" id={`comment-${comment.id}`}>
    <div className="comment-content" id={`permalink-${comment.id}`}>
      {comment.deleted ? <p className="quiet removed-comment">Comment removed.</p> : <>
        <div className="comment-avatar" aria-hidden="true">{Array.from(comment.author)[0]?.toLocaleUpperCase("en")}</div>
        <div className="comment-copy">
          <header>
            <strong>{comment.author}</strong>
            <a className="comment-date" href={`/blog/${slug}?focus=${comment.id}#permalink-${comment.id}`} title="Link to this comment">
              <NoteDate value={comment.created_at}/>
            </a>
          </header>
          <MarkdownProse bodyHtml={comment.bodyHtml ?? ""} className="comment-prose"/>
          <div className="comment-actions">
            {context.votes && <Vote slug={slug} csrf={csrf} vote={comment.vote} score={comment.score} comment={comment.id} page={page}/>}
            {comment.can_reply && <details className="comment-reply">
              <summary aria-label={`Reply to ${comment.author}`}><Icon name="reply" size={15}/> Reply</summary>
              <CommentForm slug={slug} csrf={csrf} parent={comment.id}/>
            </details>}
            {canEdit && <details className="moderate"><summary>Remove comment</summary><form action={`/api/editor/posts/${slug}/comments/${comment.id}/delete`} method="post"><input type="hidden" name="csrf" value={csrf}/><input type="hidden" name="page" value={page}/><button type="submit" className="danger-button">Confirm removal</button></form></details>}
          </div>
        </div>
      </>}
    </div>
    {comment.replies.length > 0 && <ol className="comment-replies" aria-label="Replies">
      {comment.replies.map(reply => <CommentThread key={reply.id} comment={reply} {...context}/>)}
    </ol>}
  </li>;
}

export default function Post({ site, discussion, bodyHtml, csrf, canEdit, notice }: Props) {
  const { article, comments, page, pages } = discussion;
  const slug = article.slug;
  const { discussion_label: label, discussion_heading: heading } = site.branding;
  const discussionNotice = notice === "Your comment is live." || notice === "Your reply is live." || notice === "Comment removed.";
  return <div className="reading article-page">
    <article>
      <header className="article-header">
        <nav className="article-nav" aria-label="Note navigation">
          <a href="/blog" data-rustjx-link><Icon name="back" size={16}/> All notes</a>
          <span aria-hidden="true">/</span>
          <a className="article-topic" href={`/blog?topic=${encodeURIComponent(article.topic)}#notes`}>{article.topic}</a>
          {canEdit && <a className="article-edit" href={`/editor?post=${slug}`} aria-label="Edit this note"><Icon name="edit" size={15}/> Edit</a>}
        </nav>
        {notice && !discussionNotice && <p className="notice" role="status">{notice}</p>}
        <h1>{article.title}</h1>
        {article.excerpt && <p className="article-deck">{article.excerpt}</p>}
        <div className="article-byline" id="post-vote">
          <NoteMeta note={article} author/>
          {site.post_votes && <Vote slug={slug} csrf={csrf} vote={article.vote} score={article.score} page={page}/>}
        </div>
      </header>
      <MarkdownProse bodyHtml={bodyHtml} className="article-prose"/>
    </article>
    <section className="discussion" id="discussion" aria-labelledby="discussion-heading">
      <header className="discussion-header">
        <div>
          {label && heading && <p className="eyebrow">{label}</p>}
          <h2 id="discussion-heading" className={heading ? undefined : label ? "eyebrow" : "sr-only"}>
            {heading || label || "Comments"}
          </h2>
        </div>
        <span className="result-count">{article.comment_count} {article.comment_count === 1 ? "comment" : "comments"}</span>
      </header>
      {discussionNotice && <p className="notice" role="status">{notice}</p>}
      {site.comments_open ? <CommentForm slug={slug} csrf={csrf} prompt={site.branding.comment_prompt}/> : <p className="notice">Comments are closed.</p>}
      {comments.length > 0 && <ol className="comment-list" aria-label="Comments">
        {comments.map(comment => <CommentThread key={comment.id} comment={comment} votes={site.comment_votes} slug={slug} csrf={csrf} canEdit={canEdit} page={page}/>)}
      </ol>}
      <Pagination page={page} pages={pages} href={p => `/blog/${slug}?comments=${p}#discussion`}/>
    </section>
  </div>;
}
