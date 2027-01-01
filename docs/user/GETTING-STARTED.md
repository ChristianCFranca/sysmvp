# Getting started

SysMVP is a language server, VS Code extension and command-line tool for SysML v2 and KerML. The
editor and the command line run the same analysis engine.

## Install the VS Code extension

Install the **SysMVP** extension from the VS Code Marketplace.

Once installed, open a folder containing `.sysml` or `.kerml` files and the language server starts automatically.

## Install the command-line tool

The extension includes its own copy of the tool. To use `sysmvp` in a terminal or in CI:

1. Open [GitHub Releases](https://github.com/ChristianCFranca/sysmvp/releases) and download the
   archive for your platform from the release you want: `sysmvp-cli-<version>-linux-x64.tar.gz`,
   `sysmvp-cli-<version>-darwin-x64.tar.gz`, `sysmvp-cli-<version>-darwin-arm64.tar.gz` or
   `sysmvp-cli-<version>-win32-x64.zip`.
2. Extract it and put the folder with `sysmvp` (`sysmvp.exe` on Windows) on your `PATH`.
3. Check the installation with `sysmvp --version`. It should match the documentation version you
   are reading.

Up to version 0.11.2 the command was called `spec42`. The archive still carries that name as an
alias, so existing scripts keep working.

The [CLI reference](CLI-REFERENCE.md) describes every command.

In CI, download the same archive in a job step and run `sysmvp check` on the model directory.

## Your first model

Create a new file with a `.sysml` extension and start writing:

```sysml
package MyFirstModel {

    part def Sensor {
        attribute name : String;
        port dataOut;
    }

    part def Controller {
        port dataIn;
    }

    part def System {
        part sensor : Sensor;
        part controller : Controller;
        connect sensor.dataOut to controller.dataIn;
    }
}
```

### Start a multi-file workspace from the CLI

If you use the SysMVP CLI, create a validated starter workspace with:

```bash
sysmvp init my-model
```

`my-model` must be a new or empty directory. SysMVP never overwrites files during initialization and runs its normal semantic check before reporting success. The starter includes definitions, a baseline configuration, requirements, and a small domain-type library.

## Exploring your model

Click the **V** in the activity bar. The [Model tree](MODEL-TREE.md) shows your packages as folders and
what each one declares. Click an item to go to its declaration. Upstream's **Help** and **Library** panels come
back with the `sysmvp.sidebar.showOriginal` setting, and their commands stay in the Command
Palette under **SysMVP**.

## Opening the Views panel

The **Views** panel lives in the **secondary side bar** (right side of VS Code).

- Run **SysMVP: Open Views** from the Command Palette, or
- Open **View → Secondary Side Bar** and select **Views**.

Once open, pick an authored view from the toolbar dropdown to render your model as a diagram. It
regenerates on its own as the model changes. See the [Views panel guide](DIAGRAM-VIEW.md) for the
toolbar and export options.

## Tracing elements

The **Traceability Tree** is below the Views panel.

- Place the cursor on an element to see why it exists and what realizes it.
- Open a row to follow the chain, or click it to read its declaration. The tree stays where it is.
- Double-click a row to trace from that element.

## Next steps

- [Browse the examples](EXAMPLES.md) to see what SysMVP can do.
- [Learn the Model tree](MODEL-TREE.md) to move through a model by its packages.
- [Learn about diagram views](DIAGRAM-VIEW.md) for rendering authored views.
- [Learn the Traceability Tree](TRACEABILITY-TREE.md) to follow an element to its need.
- [Set up projects and libraries](LIBRARIES.md) for standard, domain, custom, and Sysand-backed content.
- Learn SysML v2 language patterns from the [OMG SysML v2 specification](https://www.omg.org/spec/SysML/2.0/) or the in-editor **SysML v2 Quick Reference** (SysMVP sidebar → Help).
- [What's included](../reference/WHATS-INCLUDED.md) for SysMVP and bundled library versions.
