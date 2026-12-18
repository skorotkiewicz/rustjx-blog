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
  return <form className={`form-panel ${isReply ? "reply-form" : "comment-form"}`} action={`/api/blog/${slug}/comments`} method="post">
    <input type="hidden" name="csrf" value={csrf}/>
    {isReply ? <input type="hidden" name="parent" value={parent}/> : <h3>Leave a comment</h3>}
    <label htmlFor={`${key}-author`}>Your name</label>
    <input id={`${key}-author`} name="author" autoComplete="name" placeholder="Name" required maxLength={60}/>
    <label htmlFor={`${key}-body`}>{isReply ? "Reply" : "Comment"}</label>
    <textarea id={`${key}-body`} name="body" placeholder={isReply ? "Write your reply…" : prompt} rows={isReply ? 3 : 4} maxLength={1200} required/>
    <button className="button" type="submit">{isReply ? "Post reply" : "Post comment"} <Icon name="arrow" size={17}/></button>
  </form>;
}

type ThreadProps = { votes: boolean; slug: string; csrf: string; canEdit: boolean; page: number; comment: Comment };

function CommentThread({ comment, ...context }: ThreadProps) {
  const { slug, csrf, canEdit, page } = context;
  return <li className="comment" id={`comment-${comment.id}`}>
    <div className="comment-content">
      {comment.deleted ? <p className="quiet removed-comment">Comment removed.</p> : <>
        <div className="comment-avatar" aria-hidden="true">{Array.from(comment.author)[0]?.toLocaleUpperCase("en")}</div>
        <div className="comment-copy">
          <header><strong>{comment.author}</strong><NoteDate value={comment.created_at}/></header>
          <p>{comment.body}</p>
          <div className="comment-actions">
            {context.votes && <Vote slug={slug} csrf={csrf} vote={comment.vote} score={comment.score} comment={comment.id} page={page}/>}
            {comment.can_reply && <details className="comment-reply">
              <summary aria-label={`Reply to ${comment.author}`}>Reply</summary>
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
  const discussionNotice = notice === "Your comment is live." || notice === "Your reply is live." || notice === "Comment removed.";
  return <div className="article-page">
    <article>
      <header className="reading article-header">
        <a className="text-link back-link" href="/blog" data-rustjx-link><Icon name="back" size={17}/> All notes</a>
        {notice && !discussionNotice && <p className="notice" role="status">{notice}</p>}
        <p className="eyebrow"><span/> {article.topic}</p>
        <h1>{article.title}</h1>
        {article.excerpt && <p className="article-deck">{article.excerpt}</p>}
        <NoteMeta note={article} author/>
        {canEdit && <a className="text-link editor-shortcut" href={`/editor?post=${slug}`}>Edit this note <Icon name="external" size={16}/></a>}
      </header>
      <div className="reading">
        <div className="article-prose" dangerouslySetInnerHTML={{ __html: bodyHtml }}/>
        {site.post_votes && <div className="article-actions" id="post-vote">
          <div><strong>Vote on this note</strong><p>Click your vote again to remove it.</p></div>
          <Vote slug={slug} csrf={csrf} vote={article.vote} score={article.score} page={page}/>
        </div>}
      </div>
    </article>
    <section className="reading discussion" id="discussion" aria-labelledby="discussion-heading">
      <div className="section-title"><div>{site.branding.discussion_label && <p className="eyebrow"><span/> {site.branding.discussion_label}</p>}<h2 id="discussion-heading">Discussion</h2></div><span className="result-count"><Icon name="comment" size={16}/> {article.comment_count} {article.comment_count === 1 ? "comment" : "comments"}</span></div>
      {discussionNotice && <p className="notice" role="status">{notice}</p>}
      {site.comments_open ? <CommentForm slug={slug} csrf={csrf} prompt={site.branding.comment_prompt}/> : <p className="notice">Comments are closed.</p>}
      {site.comments_open && comments.length === 0 && <p className="quiet">No comments yet. Be the first to leave one.</p>}
      {comments.length > 0 && <ol className="comment-list" aria-label="Comments">
        {comments.map(comment => <CommentThread key={comment.id} comment={comment} votes={site.comment_votes} slug={slug} csrf={csrf} canEdit={canEdit} page={page}/>)}
      </ol>}
      <Pagination page={page} pages={pages} href={p => `/blog/${slug}?comments=${p}#discussion`}/>
    </section>
  </div>;
}
