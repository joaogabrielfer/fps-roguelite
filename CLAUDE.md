# How to work on this game

João designs this game over many long conversations, and conversations get cut and summed up. **A summary is never the source. These files are:**

| File | What's in it |
|---|---|
| [board/said.md](board/said.md) | Every message from João, word for word. Wins over everything else |
| [DESIGN.md](DESIGN.md) | What João decided, as it stands now. Only that, never proposals |
| [board/agreed.md](board/agreed.md) | The full text of every item João agreed to, with a list of what changed later |
| [board/todo.md](board/todo.md) | Everything asked for and not finished |
| [board/handoff.md](board/handoff.md) | How things work, and links to the pages |
| [board/topics.md](board/topics.md) | Which messages talk about what. The quickest way into `said.md` |

## When a message from João comes in

1. Put it at the end of `board/said.md`, word for word, before doing anything else.
2. Put every wish in it into `board/todo.md`, in detail and in João's order.
3. Decisions go into `DESIGN.md`, also the small ones and the ones in notes. What was turned down goes into its rejected list. Add a line to its log.
   Then add the message's number to its topics in `board/topics.md`.
4. If something new doesn't fit with something old, don't pick one quietly. Write it under "Things that don't fit together" and ask.

## Before writing a plan, a page or a feature

1. Read the part of `DESIGN.md` it belongs to, and search `said.md` and `agreed.md` for it. Don't write about the design from memory.
2. Use the words of the "Words" table. A pin is a point. A perk is something you buy with pins.
3. Say which things are João's decisions and which are your proposals.
4. Give every question on a page its own short name. Two with the same name mix up the answers.

## Always

- **Design in rounds, build a lot at once.** João wants back and forth about the design: show it first, wait for the answer. What is agreed gets built side by side, with several helpers (message 191).
- **Helpers that write code are DeepSeek V4.1 Flash,** and there can be many of them. **Opus helpers are only for models and design,** one or two at a time, because they use up João's limit (messages 143, 192 and 193). All code from helpers is read before it goes in.
- **Nothing new goes into the game with a picture borrowed from something else, or in a style João turned down.** Its own model and picture first, then merge (message 195).
- Plans are a page João can mark and copy a report from. Keep old pages and their pictures.
- Plain, simple sentences, because everything gets translated to Portuguese.
- João's picture and feel settings are the defaults. Keep tries as options in the settings.
- Commit and push to main freely. When João says not to touch the code, only documents and pages change.
- Few kinds of powerups. A new thing has to fit a kind that exists.
