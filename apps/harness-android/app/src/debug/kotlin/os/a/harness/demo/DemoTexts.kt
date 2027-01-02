package os.a.harness.demo

internal val Answer = """
The list jumped because two places asked for the end. I removed one of them, and `EndFollower` is now the **only** one that scrolls.

## What changed

- `Entries.kt` no longer scrolls by itself
- A drag turns following off, *also* during a fling
- The button leads back to the end
  1. It appears only when the end is out of view
  2. It goes away when you reach the end

```kotlin
private fun stayAtEnd() {
    if (isFollowing && rows > 0 && !list.isScrollInProgress) {
        list.requestScrollToItem(rows - 1, PAST_ANY_ROW)
    }
}
```

| State | Follows | Turned on by |
|:--|:-:|--:|
| At the end | yes | the last row in view |
| Scrolled up | no | a tap on the button |
| Sending | yes | every message you send |

> The place of the reader is never lost: a row above keeps its height.

- [x] Short replies
- [x] Long replies
- [ ] Pictures

More about lazy lists is in the [documentation](https://developer.android.com/develop/ui/compose/lists). The first try is in [Explain how the list follows](thread:2).
""".trim()

internal val Earlier = """
I looked at the three places that move the list.

1. The list itself, when it is created.
2. The message box, when it grows by a line.
3. The reply, each time a word arrives.

The first two are right. The third moves the list even when you have scrolled up to read, and that is the jump you see.
""".trim()

internal val Growing = """
A reply grows word by word, and the list must decide each time what to do with its place.

## Two readers

**At the end.** The reader watches the text arrive. Each new word can add a line, so the list asks for the end *before* it is measured. No frame shows the wrong place.

**Further up.** The reader reads something older. Then nothing may move, however much text arrives below.

```rust
pub fn markdown(text: &str) -> Parsed {
    let (blocks, tops) = Cursor::new(text).all();
    let (settled, line) = settled(text, &blocks, &tops);
    Parsed { blocks, settled, last: line }
}
```

## Why it stays fast

1. Blocks with an empty line behind them do not change any more.
2. Only the text after them is parsed again.
3. Settled blocks keep their identity, so they are not drawn again.

| Length | Parsed again |
|---|---|
| 1,000 characters | the last paragraph |
| 50,000 characters | the last paragraph |

A list is the exception: it goes on across an empty line, so it is parsed again from its start until something else follows it.

### Turned on again

Following starts again when the reader comes back to the end, taps the round button, or sends a message. That is all there is to it.
""".trim()
