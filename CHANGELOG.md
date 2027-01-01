# Changelog

## 0.4.1

- Menus: one taller than the window scrolls, a submenu without room beside its menu takes its place with a row to go back,
  and the arrow keys skip separators and unavailable entries in submenus too (fili-ui kit v0.46.0).

## 0.4.0

- Themes may bring ornaments ([decor] of the theme file, see the noel theme): snow, a frame and figures around the window, in the sidebar, on dialogs and buttons. A window that is already open takes them, and gives them back, when the theme changes. Nothing changes under a theme without them (fili-ui kit v0.43.1).

## 0.3.0

- A Minimize button in the header (fili-ui 0.24.0): the window is put aside in the taskbar and comes back to its place (`fili-window`).

## 0.2.0 - 2026-12-05

Favorite repositories: the star of a row in the sidebar (or `Ctrl+D`) puts it in a Favorites section at the top.

A branch merged into the remote default branch counts as merged, even when the local one has diverged from it (the window then says so). The remotes are fetched in the background (`git fetch --prune`, at most every ten minutes, and on Refresh).

## 0.1.2 - 2026-12-04

- Theme: fili-ui 0.20.0 (the theme's colours by name, secondary and info roles).

## 0.1.1 - 2026-12-04

- The window follows the theme in use, named themes included (Luxe...): the theme is read by the kit.

## 0.1.0 - 2026-12-02

First version: the repositories under `~/Projects` in a sidebar; the unmerged branches of the open one with their distance to the default branch, merge conflicts, and tests (GitHub checks or a local run); a merge into the default branch in one click, with undo; `fili-branch list|show|test|merge|undo` on the command line. The branch a merge goes to is the default branch of the remote, can be fixed per repository (`.git/fili-branch-default`, `[defaults]`), and can be changed in the merge dialog (`--into` on the command line). The state of each branch's pull request is shown, branches whose PR is over are hidden by default, and a branch can be deleted locally and/or on origin with Undo. A third panel draws the commit tree of the selected branch and the default branch.
