# Micferry brand

## Idea

A microphone stands in a ferry like a passenger. The hull is the holder that
every microphone icon has; the wave below is both water and sound. The colours
come from the signal flag *Kilo*, yellow and blue, which means "I wish to
communicate with you".

**Line:** Your voice, wherever Claude Code runs.
**По-русски:** Ваш голос там, где работает Claude Code.

## Files

| File | Use |
| :-- | :-- |
| `logo.svg`, `logo-dark.svg` | Sign with the name, on light and dark backgrounds |
| `mark.svg`, `mark-dark.svg`, `mark-mono.svg` | The sign alone; `mono` takes the colour of the text |
| `app-icon.svg`, `app-icon.png` | Application icon, 48 px and larger |
| `app-icon-small.svg` | Application icon, 16 to 32 px: without the wave |
| `tray/*.svg` | Menu bar and tray |
| `social.svg`, `social.png` | Link preview on GitHub |

## Colours

| Name | Value | Use |
| :-- | :-- | :-- |
| Channel | `#1F4FB8` | The only accent: buttons, links, the hull |
| Channel, dark theme | `#8FB0FF` | The same on a dark background |
| Depth | `#12306E` | The name, headings |
| Voice | `#FFC52E` | Only the voice: the capsule, the level while recording. Never text |
| Night | `#101A30` | Dark background |
| Fog | `#F3F6FB` | Light background |
| Alarm | `#C2303A` | Errors only |

## Tray

States differ by shape, because the menu bar has no colours and not everybody
sees them.

| State | Shape |
| :-- | :-- |
| `off` | everything is an outline |
| `connecting` | the hull is filled, the capsule is an outline |
| `ready` | everything is filled |
| `recording` | sound waves beside the capsule |
| `error` | an exclamation mark instead of the capsule |

## Type and tone

- The name is always lowercase in the logo and "Micferry" in text. It is set in
  Onest (SIL Open Font License) and stored as outlines.
- Interfaces use the system font.
- Plain words and short sentences. Say what happened and what to do next. No
  jokes in errors.

## Please do not

- place the sign closer to other things than the width of the capsule;
- change its colours (on other backgrounds use `mark-mono.svg`), tilt it, or add shadows and gradients;
- show the logo of Anthropic or Claude next to it: Micferry is independent.
