<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="belgeler/gorsel/logo-koyu.svg">
  <img src="belgeler/gorsel/logo-acik.svg" alt="Chibit" width="420">
</picture>

**Pixel company for your desktop.**

English | [Türkçe](README.tr.md)

[![Release](https://img.shields.io/github/v/release/Sagxiri/chibit?label=release&color=ffc845&labelColor=1f2a4a)](https://github.com/Sagxiri/chibit/releases/latest)
![Windows 10/11, Linux X11](https://img.shields.io/badge/platform-Windows%2010%2F11%20%7C%20Linux%20X11-bfd9f2?labelColor=1f2a4a)
[![Linux](https://github.com/Sagxiri/chibit/actions/workflows/linux.yml/badge.svg?branch=main)](https://github.com/Sagxiri/chibit/actions/workflows/linux.yml)
[![Windows](https://github.com/Sagxiri/chibit/actions/workflows/windows.yml/badge.svg?branch=main)](https://github.com/Sagxiri/chibit/actions/workflows/windows.yml)

<a href="https://github.com/Sagxiri/chibit/releases/latest/download/Chibit.exe"><img src="belgeler/gorsel/windows-en.svg" alt="Download for Windows" height="44"></a>
<a href="https://github.com/Sagxiri/chibit/releases/latest/download/Chibit-linux-x86_64.tar.gz"><img src="belgeler/gorsel/linux-en.svg" alt="Download for Linux" height="44"></a>

<img src="belgeler/gorsel/demo.gif" alt="Chibit running on a desktop: characters walk, come down from a window, show their moves and open the menu" width="800">

<sub>Recorded from the running app on Linux.</sub>

</div>

Chibit puts a small pixel character on your desktop. It walks along the taskbar, gets on top of your windows, reacts to your mouse and now and then has something to say. Pick one of five, each with its own temper.

> [!NOTE]
> The menu, the speech bubbles and the chat are in **Turkish only** for now.

## Characters

<img src="belgeler/gorsel/chiori.gif" alt="Chiori calls her doll and swings her blade" width="164" align="left">

### Chiori
Calm, curious, sharp-tongued tailor. Calls her doll, suggests outfits, dashes upward on a golden trail.

On Windows she also explores on her own: she walks into desktop folders and carries icons around.

<br clear="left">

<img src="belgeler/gorsel/layla.gif" alt="Layla opens a star chart, then falls asleep" width="164" align="left">

### Layla
Always short on sleep. Reads her star chart, keeps you company for a 40-minute study session, dozes off in daylight and travels on a small cloud.

<br clear="left">

<img src="belgeler/gorsel/nilou.gif" alt="Nilou dances" width="164" align="left">

### Nilou
Cheerful and restless. Has a 24-frame dance of her own, plays hide-and-seek and hops up on steps of water.

<br clear="left">

<img src="belgeler/gorsel/saber.gif" alt="Saber eats, then swings her sword" width="164" align="left">

### Saber
Serious, except about food. Greets you when picked, eats on request, swings her sword with both hands and flies on a gold and green trail.

<br clear="left">

<img src="belgeler/gorsel/skirk.gif" alt="Skirk crosses her blades and floats" width="164" align="left">

### Skirk
Cold and brief. Trains with two blades, slices the ball instead of kicking it, runs a 25-minute focus timer, sleeps in mid-air and flies instead of climbing.

<br clear="left">

## What you can do

| Action | Result |
|---|---|
| Right-click | Opens the menu: games, chat, settings, character picker |
| Drag | Picks the character up; let go while moving to throw it |
| Move the mouse over it | Pets it |
| Tray icon | Left-click shows or hides it, right-click opens the menu |

There is ball, tag and hide-and-seek, plus reactions to a fast mouse, a new window or your return after a break. Hold the mouse up high and they come after it in their own way: on a cloud, over steps of water or in flight.

On Windows they also dance when music plays. If one is inside an open folder, shake the folder window and it bounces off the walls until it gets dizzy.

## Under the hood

- **Rust, no web view.** Windows is drawn through the Win32 API, Linux through X11.
- **About 2 MB to download.** One file with all five characters inside, nothing to install.
- **Steps aside.** Drawing stops while the character is hidden or a full-screen app is open.

## Privacy

- It does not open, move or delete your files. On Windows it can change where desktop icons sit; you can turn that off in the menu.
- It does not record sound. On Windows it only reads the output volume level.
- It makes no network connection unless you write in the chat.
- **Chat is optional.** It talks through a tool you already have, Claude Code, Codex or Antigravity, and uses your own quota. It sends what you type, the last 8 exchanges, the date and time, and what the character is doing. It has no access to your screen or files.
- **Your password never passes through Chibit.** You sign in inside the tool itself. Switching tools clears the conversation. Chibit does not save the chat; Antigravity may keep its own history.

<details>
<summary><b>Connecting the chat</b></summary>

Open the menu, press the small arrow at the end of the text box and pick one. Chibit tells you whether it is ready. If you are not signed in, pick the same one again on Windows to open the tool's own sign-in window; on Linux run the command below.

| | You need | Sign-in command |
|---|---|---|
| Claude | [Claude Code](https://claude.com/product/claude-code) or the Claude desktop app | `claude auth login` |
| Codex | [Codex](https://developers.openai.com/codex) app or command line | `codex login` |
| Antigravity | The [`agy` command line](https://antigravity.google/docs/cli); the desktop app alone is not enough | `agy login` |

Antigravity support follows its documentation and has not been tested with a real account yet.

</details>

## Install

**Windows 10 and 11 (64-bit).** Download [`Chibit.exe`](https://github.com/Sagxiri/chibit/releases/latest/download/Chibit.exe) and double-click it. The file is not signed, so Windows may warn you: choose **More info > Run anyway**.

**Linux (64-bit).** Download [`Chibit-linux-x86_64.tar.gz`](https://github.com/Sagxiri/chibit/releases/latest/download/Chibit-linux-x86_64.tar.gz), then:

```sh
tar xzf Chibit-linux-x86_64.tar.gz
./chibit
```

<details>
<summary><b>Linux limits</b></summary>

- Needs X11 or XWayland. On Wayland it can only stand on windows that run through X11.
- It does not play with desktop icons and does not dance to music by itself.
- On GNOME the tray icon needs the AppIndicator extension. Without it, start the program again to bring back a hidden character.
- Wayland, the tray icon and multiple monitors have not been tested on a real machine.

</details>

**Updating.** Choose **Tamamen kapat** (Quit) in the old version, then replace the file. Your settings stay.

**Uninstall.** If **Windows ile başlat** (Start with Windows; **Bilgisayarla başlat** on Linux) is on, turn it off. Choose **Tamamen kapat**, then delete the program and its settings folder: `%LOCALAPPDATA%\Chibit` on Windows, `~/.local/share/chibit` on Linux.

## Contributing

Bug reports and pull requests are welcome in English or Turkish. Start with [CONTRIBUTING.md](CONTRIBUTING.md); report security problems as described in [SECURITY.md](SECURITY.md). Build steps and the character format are in [belgeler/GELISTIRME.md](belgeler/GELISTIRME.md) (Turkish), changes in [DEGISIKLIKLER.md](DEGISIKLIKLER.md) (Turkish).

## License and credits

The **code** is under the [MIT License](LICENSE). The **characters are not**: Chibit is an unofficial, non-commercial fan project with no ties to HoYoverse or TYPE-MOON. Chiori, Layla, Nilou and Skirk belong to HoYoverse, Saber to TYPE-MOON. Details: [NOTICE.md](NOTICE.md).
