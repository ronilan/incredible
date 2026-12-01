[Home](./wasm.md) | [Blog](./blog/index.md)

---

# You Have Two Users

Since, like forever, it was obvious that the intended user of a software library and/or a framework is a software engineer. That abstract imaginary user would watch over the shoulder of the framework author, making sure their APIs are organized, follow conventions, and are easy to understand. They would be the ones for whom docs, tutorials and examples would be written. And those written materials, in turn, would be considered an integral part of the product.

That was how I thought about things when I started working on my little TUI project just over a year ago. However, over the past couple of months, as Incredible.rs was put to the test, and as we gear towards some kind of public release, it became apparent that this was not the case anymore.

You have two users.[^1]

![You Have Two Users](images/you-have-two-users.png)

## Agent & Engineer

Regardless of where you stand on the AI-generated code debate, the probability that any framework, be it [React](https://react.dev/), [Ratatui](https://ratatui.rs/), or [Django](https://www.djangoproject.com/), is used to build apps by a human who does not use a coding agent is decreasing rapidly and will approach zero soon, if it has not reached that point yet.

The process by which the software engineer interacts with the product has dramatically changed. The agent is now the middleman.[^2]

As recently as November of 2026, the React website stated that *“Two million developers from all over the world visit the React docs every month.”* If I had to guess, I’d say that that number is already mostly non-human, and that the agent share will be increasing rapidly. The agents are now the ones who make first contact with the product and are the ones reading the docs, tutorials and examples.

This brings up several challenges and opens some opportunities for a new framework.

## The good

Getting users to test a framework was never easy. With the agent being the user mostly interacting with the API, finding users with varying levels of intelligence and a never-ending enthusiasm for coding has become much (much) easier.

One can now get multiple, cheap instances of first contact with the product. Finding a fresh-off-the-boat user is as easy as starting a new session. Such a thing was just not feasible before the agents arrived.

The agents also work long hours, never get frustrated, forgive misdirections, and will refactor again and again and again for whatever whim one may have. They aren't shy either. With a few clicks, you can get them to fully verbalize their “thought” process.

Watching an agent work with a framework, how they “hack” an app around gaps, where they get confused by naming, and where a failure to use a nuanced toolbox ends with a subpar result, is just as, if not more, valuable than watching any live engineer do the same. Assuming they even had the patience for it.

## The bad

While the agents have endless patience, it seems like human patience is decreasing. The engineer is no longer expecting a successful cross-platform compiled [Hello World](./blog/hello-world.md). They want a fully functioning product out of a one-shot prompt. This is extremely challenging for a new framework or lib.

To paraphrase a movie quote[^3], there is no such thing as a good coding model; there's trained and there's untrained. When it comes to new frameworks, all the agents are by definition untrained. They’ll happily spit React, Ratatui or anything and everything in Python, but they have to fill their context with Incredible’s code time and time again in order to just reproduce the simplest patterns.

The Software Engineers of yore also had an affinity with new things. Regardless of where the knack came from, it allowed for rehydration of the ecosystem. With the coding agents having an inverse affinity, framework usage now depends mostly on what agents already know. Anything new is at a huge disadvantage. Going back to the React website, React being *"something that people and teams can agree on"* is now less important than being something agents agree on.

## And the real world

So, what would one do?

Easy. Adapt. More code samples, fewer tutorials. More explicit rules, fewer explanations. More “How,” less “Why.” And more agent runs. A lot more agent runs. Which brings up another related point.

The benefits a developer may have from publicly releasing a framework, regardless of license, have always been questionable. Intangibles were always more likely than a windfall. That hasn’t changed. What has changed is that there now exists an entity, the inference provider, whose business model is selling tokens directly against the frameworks. If you released your work under a permissive license, let's say four years ago, well, that is, to directly quote another movie[^4], spilled milk under the bridge; but if you haven’t, that’s another new thing to consider.

And we’ll leave it here[^5].

Ron  
November 29, 2026

---

[Home](./wasm.md) | [Blog](./blog/index.md)

[^1]: Which may sound like the classic political joke: [You have Two Cows](https://en.wikipedia.org/wiki/You_have_two_cows) but feels a little more like the classic software engineering joke: [Now you have Two Problems](https://regex.info/blog/2006-09-15/247).

[^2]: Or middleperson, or more appropriately, middleware.

[^3]: Denzel Washington to Dakota Fanning, Man on Fire, 2004: https://www.youtube.com/watch?v=4WYlRcuLpR4

[^4]: Jeremy Irons to the star-studded cast, Margin Call, 2011: https://www.youtube.com/watch?v=eO27wnZXmKM

[^5]: If you'd go to the [WASM](./wasm.html#blog/you-have-two-users.md) version of this site, which is actually built with Incredible, you'll notice that Incredible's MarkdownArea element supports footnotes. You may also see that several of the [human raised issues](https://news.ycombinator.com/item?id=49918980) have been addressed, including showing link path, click the scroll bar tracks, and double- and triple-click selection. Remember, Ctrl+C copies. Just another demo....