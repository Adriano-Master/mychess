# Appearance and preferences

**In this chapter:** how to change the theme (light or dark), the accent color, the board and the pieces, how to choose between the drop-down menus and the ribbon, how to change the language, how to arrange the panes and where MyChess keeps your preferences.

## The Appearance window

Choose **View > Theme...**. The **Appearance** window has four tabs down the side and shows a **preview** of what you pick. The choices stay as a draft: **nothing changes in the program until you press Apply**. **Cancel** (or `Esc`) discards them. `Enter` applies them.

If a choice was changed and not applied yet, the tab shows "Changed, not applied yet".

### Theme tab

- **Mode**: **System** (follows the theme of your computer), **Light** or **Dark**.
- **Accent color**: the color of the buttons, tabs and selections. There are nine samples: **MyChess green** (the default), **Blue**, **Purple**, **Pink**, **Red**, **Orange**, **Yellow**, **Green** and **Gray**. The chosen color is marked. MyChess adjusts the contrast so that the text stays readable in every combination of mode and color.

### Board tab

- **Board theme**: the colors of the squares. The themes are **Green** (default), **Blue and white**, **Blueish**, **M. Thomas**, **Green and yellow**, **Brown**, **Tan**, **Grey**, **Rosy** and **Steel blue**.
- **Coordinates** (the letters and numbers of the files and ranks): **None**, **Outside**, **Outside, both sides** or **Inside**.

### Pieces tab

- The piece set: **Cburnett** (default), **Merida**, **Chessnut**, **RhosGFX**, **Fantasy**, **Spatial**, **Celtic** and **MPChess**. The pieces are vector drawings, so they stay sharp at any screen size.
- **Material**: what to show about the captured pieces. **Off**, **Difference** (the material advantage only) or **Captured pieces** (the pieces themselves).

### Players tab

Controls the **player strips**, the bars with the name of each side above and below the board:

- **Show strips**: turns them on and off. Turned off, you see "The player strips are hidden.".
- **Avatars**, **Clocks** and **Ratings**: what each strip shows.
- **Compact strips**: a shorter version.

## Other appearance options in the View menu

These options sit straight in the **View** menu and take effect at once:

- **Notation list**: how the notation is shown (see [The board and the game](02-tabuleiro-e-partida.md)).
- **Sounds...**: opens the sound options (see [Playing](07-jogar.md#sounds)).
- **Side to move**: shows a circle beside the player whose turn it is.
- **Highlight last move**.
- **Highlight legal moves**: shows, when you pick a piece up, the squares it can go to.
- **Show colored squares and arrows**: turns the marks drawn in the comments on or off.
- **Animation time**: **Off** or a duration in milliseconds for the movement of the pieces.
- **Evaluation bar**, **Number the engine arrows**, **Evaluation bar options** and **Engine arrows**: see [Engines and analysis](06-engines-e-analise.md).
- **Status bar**: shows or hides the bar at the bottom.

## Menu style

There are two ways to see the commands of the program:

- **Drop-down lists**: the traditional menu bar (File, Edit, Game...). This is the default.
- **Ribbon**: a row of tabs (the same menus) with the commands grouped into large buttons with an icon, in the style of office programs. Hover a button to see its description and its shortcut.

To switch, use **View > Menu style** and choose **Drop-down lists** or **Ribbon**. The change takes effect at once, without a restart. In the ribbon, **Collapse the ribbon** (or a double click on the active tab) hides the buttons and leaves only the tabs, to free up space; **Expand the ribbon** brings them back. Clicking a collapsed tab shows the ribbon for a moment.

The keyboard shortcuts work in both styles. In the ribbon, the buttons cannot be reached with the `Tab` key yet.

## Language

**View > Language** offers **System** (uses the language of your computer), **English** and **Português**. The change takes effect at once.

*Status: in development (only these two languages exist; the plan is to bring in the languages of Scid vs PC as well).*

## Panes and layout

The screen is made of panes that you can rearrange (see [First steps](01-primeiros-passos.md)).

### Showing, hiding and arranging panes

- **View > Panes** shows and hides each pane: **Moves**, **Information**, **Comment**, **Analysis**, **Game graph**, **Opening tree**, **Opening books** and **Game list**. Other panes (tablebases, report, tournament, EPD, statistics) open from their own menus.
- Every pane has a **×** to close it.
- Drag a divider to change the size of a pane.
- Drag a pane and drop it onto another to join them into **tabs**.
- Right-click the tab to open its context menu. **Detach to a new panel** takes the pane out of the group and puts it alone beside it. **Move to top**, **Move to bottom**, **Move to left** and **Move to right** put the pane alone in a new panel above, below, to the left of or to the right of the group it came from. All of them are disabled when the group has a single pane.
- **View > Reset layout** goes back to the original arrangement.
- `F11` turns full screen on and off (**View > Full screen**). Full screen hides nothing of the interface and is not remembered: the program always starts in a window.
- `Ctrl+Shift+Right arrow` and `Ctrl+Shift+Left arrow` make the board larger and smaller.

MyChess remembers the layout, the size of the window and the open tabs.

### The five saved layouts

Like Scid vs PC, MyChess keeps up to **five layouts** in numbered slots. Slots 1 to 3 come filled from the factory: **Board and notation**, **Analysis** and **Database**. Slots 4 and 5 start empty and show as **Layout 4 (empty)** and **Layout 5 (empty)**.

- **View > Save layout** opens the list of the five slots; pick one to store the current arrangement. The status bar says "Layout 2 saved". If the slot already holds an arrangement, the program asks first, with **Replace layout**: "*name* already holds an arrangement. Replace it?", and only writes if you confirm with **Replace**.
- **View > Restore layout** opens the same list; pick a slot to apply it ("Layout 2 restored"). An empty slot is disabled.
- **View > Rename layout** asks for the name in the **Name of layout 2** dialog (up to 40 characters). An empty name brings back the default label ("Layout 2").
- **View > Clear layout** empties the chosen slot without asking ("Layout 2 emptied").
- **View > Load layout 1 at start-up**, off by default, makes the program start with the layout of slot 1.

`F1` with one of these dialogs open opens this section of the manual.

### What a layout stores

A layout stores:

- the arrangement of the panes, in **proportions** of the window (not pixels), so it adapts to any screen size;
- the tabs of each group and which one is active;
- the width and height of the window, and whether it was maximized.

A layout does **not** store the position of the window on the screen, which is left to the system. Restoring a layout with the analysis pane visible also **does not start any engine**: the pane appears, and you turn the analysis on when you want it.

*Status: in development (panes that float off the main window and become system windows are missing).*

## Preferences

MyChess keeps your choices in a text file called `preferences.toml`, in the configuration folder of your user on the system (on Linux, inside `~/.config`; on Windows, inside `AppData`). It holds the theme, the language, the columns of the game list, the notation options, the engines and much more. There is no need to edit it by hand; the program keeps it up to date by itself.

If the file is damaged, MyChess keeps a copy (`preferences.toml.corrupt`) and goes back to the default values, saying "The preferences file could not be read; the defaults are used". If it comes from a newer version, the notice is "The preferences come from a newer version".

### Custom keyboard shortcuts

The shortcuts can be changed in the `[shortcuts]` section of `preferences.toml`, with the name of the action and the key. For example: `FlipBoard = "Command+F"`. `Command` is `Ctrl` on Linux and Windows and `Cmd` on macOS. To turn a shortcut off, leave the value empty (`""`). If the new key already belongs to another action, MyChess ignores the change and says "The key for *action* is already used by *other action*". The list of the action names and of the default keys is in [Keyboard shortcuts](12-atalhos-de-teclado.md).

*Status: in development (there is no preferences window to edit the shortcuts yet; the change is made in the file).*

## See also

- [First steps](01-primeiros-passos.md)
- [The board and the game](02-tabuleiro-e-partida.md)
- [Keyboard shortcuts](12-atalhos-de-teclado.md)
- [Frequently asked questions and troubleshooting](13-perguntas-frequentes.md)
