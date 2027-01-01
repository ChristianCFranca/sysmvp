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
- Two packages at the top with one name are two packages (KerML 8.2.3.5.4), so the tree shows both,
  each with its file. SysMVP warns about them too.
- A folder with several projects shows one tree for each.
- **Libraries**, at the end, holds the standard library and the others the project uses.

## Moving around

| Action | Result |
| --- | --- |
| Click an item | The editor goes to its declaration, and opens the file if it is closed. The keyboard stays in the tree. |
| Click the arrow of an item | It opens or closes. |
| **Open View**, on the row of a view | The [Views panel](DIAGRAM-VIEW.md) draws it. |
| **Sort Alphabetically** | Packages come first, then the other elements by name. Click again for the order of the file. |
| **Show Imports, Comments and Successions** | The tree also lists `import`, `expose`, `doc`, comments, `first ... then`, annotations such as `@Safety`, and actions with nothing in them. |
| **Collapse All** | Every item closes. |

The tree follows the model as you type. While an analysis runs, and when one fails, it keeps what it
last showed.
