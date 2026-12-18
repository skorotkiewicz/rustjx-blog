use std::io;

use crate::{
    settings::Settings,
    storage::{Metadata, Post, Store, StoredComment, Threads},
};

pub const FEATURE: &str = "the-quiet-work-of-paying-attention";

pub fn once(store: &Store, settings: &mut Settings) -> io::Result<()> {
    for (slug, title, excerpt, body, topic, day) in NOTES {
        if !store.available(slug)? {
            continue;
        }
        if settings.topic(topic).is_none() {
            settings.topics.push(topic.into());
        }
        settings.last_post_id += 1;
        let post = Post {
            meta: Metadata {
                id: settings.last_post_id,
                title: title.into(),
                excerpt: excerpt.into(),
                author: "Ellis Reed".into(),
                topic: topic.into(),
                date: format!("{day}T12:00:00Z"),
            },
            body: body.into(),
        };
        let mut threads = Threads::default();
        if slug == FEATURE {
            settings.last_comment_id += 1;
            threads.comments.push(StoredComment {
                id: settings.last_comment_id,
                author: "Sam Rivera".into(),
                body: "I tried this on my walk home today. Turns out there is a fig tree on a street I have walked down for six years. Thanks for the reminder.".into(),
                created_at: "2026-06-08T12:00:00Z".into(),
                ..Default::default()
            });
        }
        store.create(slug, &post, &threads)?;
    }
    settings.demo_seeded = true;
    Ok(())
}

const NOTES: [(&str, &str, &str, &str, &str, &str); 7] = [
    (
        FEATURE,
        "The quiet work of paying attention",
        "On taking the long way home, noticing what changes, and making a little more room for the ordinary.",
        "Last winter I started taking the longer route home. It adds eleven minutes and passes a vacant lot with a crow that seems to be in charge of the place. I used to spend those minutes on my phone. Now I can tell you exactly when the brambles started running over the fence.\n\n## The things that repeat\n\nNoticing is different from looking for something. When I look for a thing, the world becomes a series of obstacles between me and it. When I notice, I don’t know what counts yet. A dog scratches at a door. Someone has painted one pane of glass blue. The lamplighter has been replaced by a timer that comes on a little too early.\n\nPart of the work is going back. One walk tells you what a place looks like. The fiftieth shows you how slowly some things change and how quickly others do. The vacant lot is mostly bare in February. By May you can barely see the soil.\n\n## Leave a little room\n\nA friend who keeps a garden told me she takes notes after it rains, because that’s when she can see where the water actually goes. She doesn’t plan the whole garden around her notes. She just knows where not to put the rosemary.\n\nI like that scale of observation. A small thing can be useful without becoming a lesson for everything. Sometimes what you notice on the walk home is simply that the crow has company. That’s enough to make it worth taking the long way tomorrow.",
        "Life",
        "2026-06-06",
    ),
    (
        "in-praise-of-unfinished-things",
        "In praise of unfinished things",
        "A few thoughts on keeping a sketchbook, abandoning the good idea, and letting a project breathe.",
        "Halfway through a drawing last summer, I decided the chair I’d been working on looked more like a ladder. I put the sketchbook away. When I opened it again in October, the ladder was the only part I liked.\n\n## Let it sit\n\nA deadline can be useful, particularly if someone is waiting for you. But very few of the things on my desk are waiting for an audience. The unfinished ones feel less like obligations when I think of them as materials: a sentence to borrow, a color to use somewhere else, a question I’m still figuring out how to ask.\n\nI used to tear the awkward pages out of sketchbooks. Now I date them and turn the page. I get a better record of what I was trying, and less fear of getting it wrong next time.",
        "Craft",
        "2026-05-28",
    ),
    (
        "a-smaller-internet",
        "A smaller internet",
        "What I miss about personal websites, and how to find a little of that feeling again.",
        "When I was fourteen, I bookmarked a page called Michael’s Cranes. There were no instructions on it, just photographs of paper cranes arranged by month. I don’t remember how I found it. I remember going back.\n\n## A place, not a feed\n\nA personal site can do something a profile can’t: it can stop making sense to everybody but the person who owns it. A page may link to four friends and nothing else. The archive might be hand-written. The name of somebody’s favorite tree might be right there in the footer.\n\nIf you miss that internet, try following the links out of the places you already read. Look for an about page, a links page, or a note in the footnotes. Finding one good site this way feels like learning a shortcut between streets you already know.",
        "Technology",
        "2026-05-19",
    ),
    (
        "the-case-for-a-long-lunch",
        "The case for a long lunch",
        "Taking an hour in the middle of the day isn’t always practical. When it is, here’s why I do it.",
        "On Fridays the bakery near my apartment makes a loaf with olives in it. The first time I bought one, I planned to eat a little while answering email. Instead I brought it out onto the steps. My neighbor came by with a tomato and we split the loaf between us.\n\n## An hour without a purpose\n\nThere’s a difference between a break you take in order to work better and one you take because you wanted to have lunch. I don’t think the second needs to justify itself. But it does make the day feel longer in the best possible way.\n\nThe next Friday I brought a knife and some salt. We have been doing that ever since the tomatoes came in.",
        "Life",
        "2026-05-12",
    ),
    (
        "books-worth-lending",
        "Books worth lending",
        "A shelf of good books is one thing. A shelf that keeps coming and going is something else.",
        "I dropped a friend’s copy of a book in the bath ten years ago. I replaced it that week. She kept both copies: the new one for reading and the warped one because, she said, it had finally started to look like hers.\n\n## On the way back\n\nI like lending books with no particular expectation of getting them back. What comes back instead is a sentence somebody marked or a conversation about a minor character. Sometimes a book someone lends me becomes a place we know in common.\n\nIf I loved the book enough to need it twice, it’s usually easy enough to find another copy. The company is harder to replace.",
        "Culture",
        "2026-04-30",
    ),
    (
        "things-your-hands-remember",
        "Things your hands remember",
        "Clumsy first attempts, familiar tools, and the pleasure of being a beginner again.",
        "I hadn’t turned a piece of wood in years. At the workshop my first cut was terrible, but my left hand still knew where to rest. The teacher noticed. She said to keep my eyes on the edge and trust the other hand to be where it needed to be.\n\n## Starting over\n\nThere are things I can explain and others I can only show. How much to loosen the blade, what it feels like to brush the dust off too soon, how to hear when the speed is wrong. If you haven’t felt it, the words only take you so far.\n\nThe workshop holds open hours on Tuesdays. I go when I can, and never take on anything I can’t afford to spoil.",
        "Craft",
        "2026-04-22",
    ),
    (
        "a-walk-without-a-map",
        "A walk without a map",
        "Getting a little lost in a neighborhood I thought I knew.",
        "I left my phone at the apartment and walked in the direction of the river. After a dozen blocks I was walking the other way. I had followed the shade instead of my original plan.\n\nThe payoff was a tiny park behind the school. It wasn’t a secret. There were three families and an excellent public bench. I’d just never had a reason to walk down to the end of that street before.\n\nI’ve put it on the map now, but I’m not sure I should have. The next time I go for a walk I’d like the freedom to find something else.",
        "Life",
        "2026-04-10",
    ),
];
