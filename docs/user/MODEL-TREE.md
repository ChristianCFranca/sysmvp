# Model tree

Click the **V** in the activity bar. The **Model** tree shows the project by what it declares: the
packages are the folders, and each element is an item with the icon and the colour of its kind. Files
are not a level of the tree, because they are not one of the model. An item at the top says in grey
which file declares it.

![The Model tree of a kettle beside its source: the package Design is open and lists the bindings, connections and flows of the part kettle, and the one clicked is at the cursor in the editor](../../vscode/media/marketplace/model-tree-light.png)

## Reading the tree

- A definition and its usages have one icon. It is filled for the definition, and dashed for a `ref`.
- The colour is that of the family: parts and items are blue, values are yellow, ports and connections
  are pink, behaviour is orange, requirements are green, cases and people are purple, views are teal.
- The ID comes before the name, as in `N-01  boilQuickly`. The type comes after it, in grey.
- An element without a name shows what its author wrote: the ends of a `connect`, or those in the
  body of a `#derivation connection`, the payload and the ends of a `flow`, the requirement and the
  element of a `satisfy`.
- Rest the pointer on an item to read its `doc`, such as the text of a requirement, with its kind, its
  file and its line.
- Two packages at the top with one name are two packages (KerML 8.2.3.5.4), so the tree shows both,
  each with its file. SysMVP warns about them too.
- A folder with several projects shows one tree for each. When the settings file of one is not valid, a
  message at the top says so and the others stay.
- **Libraries**, at the end, holds the standard library and the others the project uses.

## Moving around

| Action | Result |
| --- | --- |
| Click an item | The editor goes to its declaration, and opens the file if it is closed. The keyboard stays in the tree. |
| Click the arrow of an item | It opens or closes. |
| **Open View**, on the row of a view | The [Views panel](DIAGRAM-VIEW.md) draws it. |
| **Search the Model...**, or `Ctrl+F` (`Cmd+F` on a Mac) in the tree | It finds elements [anywhere in the model](#searching). |
| **Sort Alphabetically** | Packages come first, then the other elements by name. Click again for the order of the file. |
| **Show Imports, Comments and Successions** | The tree also lists `import`, `expose`, `doc`, comments, `first ... then`, annotations such as `@Safety`, and the `entry;` of a state. |
| **Follow the Cursor** | The button is blue while it is on, which it is at first. Click it to turn it off. |
| **Collapse All** | Every item closes. |

### Searching

Click the magnifier and write. The results change as you write, the closest names first and those of
the libraries last. Move through them with the arrows and the tree shows where each one is. Press
`Enter` to go to its declaration, or `Esc` to stay where you were.

| Write | To find |
| --- | --- |
| `mass` | What has `mass` in its name, in capitals or not |
| `R-1` | What has that ID |
| `port def`, `satisfy`, `actor` | Elements by kind or role, after those with the word in their name |
| `requirement heat` | The requirements with `heat` in their name |
| `Jug::mass` or `mass jug` | Each `mass` inside something with `jug` in its name |
| `jug.spout` | A `connect`, `flow` or `satisfy` without a name, by what it says |

The search covers what the tree shows, closed items and **Libraries** included. To find an `import` or
the text of a comment, turn on **Show Imports, Comments and Successions** first.

### Following the cursor

Move the cursor in the editor and the tree selects the item that declares what is under it, and opens
the items above it. The keyboard stays in the editor.

- It is the innermost item around the cursor. On something the filter hides, such as an `import`, it is
  the nearest item above it that the tree shows.
- In a library file it goes to the item under **Libraries**.
- The tree follows only while it is on screen. When you come back to it, it goes to the cursor.
- An item you close stays closed while the cursor is in the same element.

## When the model changes

The tree follows the model as you type. While an analysis runs, and when one fails, it keeps what it
last showed.
