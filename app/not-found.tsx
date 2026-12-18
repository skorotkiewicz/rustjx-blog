import { Icon } from "./components/common";

export default function NotFound() {
  return <section className="reading simple-page">
    <p className="eyebrow"><span/> 404 / Page not found</p>
    <h1>Nothing in this margin.</h1>
    <p>This page might have moved or been removed.</p>
    <a className="button" href="/blog" data-rustjx-link><Icon name="back" size={17}/> Back to the archive</a>
  </section>;
}
