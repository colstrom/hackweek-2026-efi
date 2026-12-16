# Principles of the Playground

> *"Imagining a better future is essential to building the roads that get us there."*

The industry lost the plot a long time ago. Somewhere along the way, we traded play and love of our craft for trend-chasing, enshittification, and sterile design. Hustle culture has replaced exploration and discovery — metrics, immediate utility, and monetization paths bias everything toward familiar, well-trodden ground.

Not everything needs to be a "side hustle", have a business case, or even have any purpose beyond taking an idea and giving it form.

We build because we can. Programming should be fun, and love of the craft is what shields us from burnout.

## 1. Play with Potential

The computer is more than just what it came with; it can do or be what we want.

It's a bit like a bin of old LEGO. Only building what's pictured on the box was never the point — why stop there, when we already know what that looks like? Far more fun is seeing what else is waiting to be discovered among the bricks. A bin of basic bricks contains a castle, a spaceship, a dinosaur, a skyscraper, a sword and shield, a dragon made from the same pieces that could have made the castle. They're all sitting there in a superposition of play, waiting to be brought into reality. There's no wrong way to play with them either: if you build a stegosaurus from the ruins of a castle, people call that creative and awesome. Nobody looks at it and goes, "well, _ackshually_, the box clearly shows a castle with four spires and a drawbridge — dinosaurs aren't even period-accurate." 🤓

Curiosity and discovery, exploration and wonder, they feed into each other, and become a virtuous feedback loop. It's fascinating, so we want to do more, and the more we do, the more we learn, and the more we learn, the more possibilities unfold.

Competence emerges from immersion. Confidence is a consequence of failing so many times it feels like we only reached success by running out of mistakes to make, and realizing that every one of them didn't stop us — it just re-routed the adventure for a bit.

If we needed concrete use cases to pull us deeper into the arcane, we probably never would have fallen in love with the craft in the first place.

## 2. Toys and Tools Are the Same Craft

People like to act like the distinction between a toy and a tool is something other than how we use it — like a toy isn't fit for purpose, or "real work" should come with serious expressions and whimsy has no place in the workplace. When we build things because we want them to exist, they don't show up in neat little buckets like that.

Putting real care into a toy makes it more fun to play with, not less. Writing robust help text for a toy CLI helps us understand how it can be used, what should or shouldn't be optional, and where defaults can be inferred. Carving out domain-specific types that enshrine our assumptions in the model itself — playing the "parse, don't validate" game with an EmailAddress(String) instead of a raw String — means we don't have to hold all that domain knowledge in our heads at once. It frees up our brains to think in simpler shapes, and that's less friction when we're playing with it.

Some folks argue that "production code" needs complex testing frameworks with mock web services and databases, and the fragility of the test harness ends up overshadowing most of what the tests prove anyway. Take a UEFI project doing graphics work: should we build a way to inspect QEMU display buffers just to validate code that uses GOP rather than raw framebuffers? If we keep the drawing logic cleanly separated, we can test it like any other code, with no weird custom testing framework that we can botch just as easily as the code itself, if not easier. Then we can trust that as long as we call the GOP side properly, QEMU will do the right thing, because if it doesn't, that's their bug, not ours.

Does one put in the effort to separate that logic for a toy? The question itself is absurd — it misses the point. We build nice things because they help us understand the problem space better, and quality emerges from that. Quality is more than a score; there's a visceral aspect to it. If a metric doesn't make our code either feel better to use, or work better, then what is it even doing? The game isn't "make number go up or down", the game is "build cool things that solve interesting problems" — and discovery is a perfectly valid definition of an interesting problem.

## 3. Build the Box to Fit Reality

Requirements are emergent from what we're trying to do. In a sense, perfect requirements need perfect knowledge of the solution, which is kinda hard to have before building it (assuming causality as a constraint... for the cases where that's not true, don't pretend to know what principles apply).

Heck, requirements that clearly identify the problem space often seem to be in short supply. Often, we can fill in those gaps by just building something, even if that something is only vaguely shaped like part of the problem. Build a few things that exercise dodgy parts of the system, and see what emerges. Overlapping functionality and real boundaries tend to show up once we see things in action.

Reality is almost always messier than theory. Rather than trying to shove reality into a beautifully designed box, we want to identify what reality is shaped like, and build the box to fit it — with the appropriate supports to hold it in place.

## 4. Keep the Missing Puzzle Pieces

Ideas don't exist in a vacuum, and the context an idea was formed in is as much a part of it as the thought itself. Knowledge grows at the intersection of derivative and cumulative.

Sometimes we stumble onto part of a larger puzzle before all the pieces exist — an algorithm without the hardware to make it practical, a design that can't yet run at a scale big enough to pay off, or a missing insight that unlocks a whole batch of ideas just beyond our reach. Things sit on shelves for ages until the rest of the pieces arrive.

That's a big part of why we need to set practicality aside sometimes and just fuck around, play, explore, and learn things, trusting that once the knowledge is there, we'll find a use for it. Even if we can't see it today, someone else might hold a different part of the puzzle, and by sharing openly, we let those pieces end up in more hands.

If we genuinely believe that knowledge has intrinsic value, then sharing it enriches us all — we're multiplying something that isn't consumed in the process. Think about science over the ages: someone can spend a lifetime exploring a subject, with all the false starts, dead ends, and failed experiments that came with the journey, distill it into a few volumes of text, and future generations can spend a few semesters studying that work to get decades' worth of knowledge to build on and branch out from.

## 5. Keep Recess Free of Homework

Carving out and protecting space for something to grow is necessary, even if it isn't sufficient. If we fill all our time with rigidly planned outcomes, nothing has space to grow, and just leaving the space there doesn't magically make things happen either. But the more we share that space, enter it with intention, and respect the ritual of it, the more opportunities there are for things to take root, and then we can nurture them.

People tend to think they know where the edge of their comfort zone is, when the best anyone can really do is remember where it was the last time they stepped over that line. There are thoughts we're unlikely to think without certain conceptual scaffolding already in place — like expecting a brand-new human who hasn't figured out object permanence to grapple with how they're perceived by someone else. We don't know what we don't know, and we're pretty terrible at remembering what it was like not to know things once we've learned them.

While "I don't know" can be anxiety-inducing, it's also a very reliable indicator that there's stuff available to learn. A lot of feelings are experientially adjacent, and with a little nudge we can cross-wire that reflex — learning to read the discomfort of not knowing as excitement instead of stress.

Permission to fail is often all people need to actually go for it. Dead ends are still lessons — if an experiment bombs out, that's still something worth sharing, and we shouldn't devalue the effort just because something didn't pan out right away. Once we know something, our eyes are open to see ways to use that knowledge in ways they couldn't have been before.

---

*Fuck around. Learn shit. Share what you find.*
