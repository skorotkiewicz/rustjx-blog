import { Art } from "../../components/art";
import { Icon, NoteDate, NoteMeta, Pagination, type Article, type Comment } from "../../components/common";

type Props = {
  discussion: { article: Article; comments: Comment[]; page: number; pages: number };
  csrf: string; canEdit: boolean; notice: string | null;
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

function ArticleBody({ body }: { body: string }) {
  return <div className="article-prose">{body.split(/\r?\n\s*\r?\n/).map((block, index) => {
    const text = block.trim();
    if (!text) return null;
    if (text.startsWith("## ") && !text.includes("\n")) return <h2 key={index}>{text.slice(3)}</h2>;
    return <p key={index}>{text}</p>;
  })}</div>;
}

export default function Post({ discussion, csrf, canEdit, notice }: Props) {
  const { article, comments, page, pages } = discussion;
  const slug = article.slug;
  return <div className="article-page">
    <article>
      <header className="reading article-header">
        <a className="text-link back-link" href="/blog" data-rustjx-link><Icon name="back" size={17}/> All notes</a>
        {notice && notice !== "Your comment is live." && notice !== "Comment removed." && <p className="notice" role="status">{notice}</p>}
        <p className="eyebrow"><span/> {article.topic}</p>
        <h1>{article.title}</h1>
        <p className="article-deck">{article.excerpt}</p>
        <NoteMeta note={article} author/>
        {canEdit && <a className="text-link editor-shortcut" href={`/editor?post=${slug}`}>Edit this note <Icon name="external" size={16}/></a>}
      </header>
      <figure className="article-art"><Art variant={article.art}/></figure>
      <div className="reading">
        <ArticleBody body={article.body}/>
        <div className="article-actions" id="post-vote">
          <div><strong>Vote on this note</strong><p>Click your vote again to remove it.</p></div>
          <Vote slug={slug} csrf={csrf} vote={article.vote} score={article.score} page={page}/>
        </div>
      </div>
    </article>
    <section className="reading discussion" id="discussion" aria-labelledby="discussion-heading">
      <div className="section-title"><div><p className="eyebrow"><span/> In the margins</p><h2 id="discussion-heading">Discussion</h2></div><span className="result-count"><Icon name="comment" size={16}/> {article.comment_count} {article.comment_count === 1 ? "comment" : "comments"}</span></div>
      {(notice === "Your comment is live." || notice === "Comment removed.") && <p className="notice" role="status">{notice}</p>}
      <form className="form-panel comment-form" action={`/api/blog/${slug}/comments`} method="post">
        <input type="hidden" name="csrf" value={csrf}/>
        <h3>Leave a comment</h3>
        <label htmlFor="comment-author">Your name</label>
        <input id="comment-author" name="author" autoComplete="name" placeholder="Name" required maxLength={60}/>
        <label htmlFor="comment-body">Comment</label>
        <textarea id="comment-body" name="body" placeholder="What did this note bring to mind?" rows={4} maxLength={1200} required/>
        <button className="button" type="submit">Post comment <Icon name="arrow" size={17}/></button>
      </form>
      {comments.length === 0 && <p className="quiet">No comments yet. Be the first to leave one.</p>}
      {comments.length > 0 && <ol className="comment-list" aria-label="Comments">{comments.map(comment => <li className="comment" key={comment.id} id={`comment-${comment.id}`}>
        <div className="comment-avatar" aria-hidden="true">{Array.from(comment.author)[0]?.toLocaleUpperCase("en")}</div>
        <div className="comment-copy">
          <header><strong>{comment.author}</strong><NoteDate value={comment.created_at}/></header>
          <p>{comment.body}</p>
          <div className="comment-actions"><Vote slug={slug} csrf={csrf} vote={comment.vote} score={comment.score} comment={comment.id} page={page}/>
            {canEdit && <details className="moderate"><summary>Remove comment</summary><form action={`/api/editor/posts/${slug}/comments/${comment.id}/delete`} method="post"><input type="hidden" name="csrf" value={csrf}/><button type="submit" className="danger-button">Confirm removal</button></form></details>}
          </div>
        </div>
      </li>)}</ol>}
      <Pagination page={page} pages={pages} href={p => `/blog/${slug}?comments=${p}#discussion`}/>
    </section>
  </div>;
}
