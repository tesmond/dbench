# dbench

A minimalist PostgreSQL database browser built with Rust and egui.

## Features

- **Postgres Server & Database Browser**: Connect to PostgreSQL servers and browse databases, schemas, tables, views, functions, etc.
- **SQL Query Editor**: Write and execute SQL queries with results display.
- **Table & Schema Design Tools**: Visual table designer with drag-and-drop column creation, data type selection, and constraints.
- **Data Viewing and Editing**: View and edit table data.
- **Backup & Restore**: Tools for database backup and restore operations.
- **Execution Plan Visualization**: Display query execution plans.
- **Role/User Management**: Manage database roles and users.
- **Logs and Notifications**: View database logs and system notifications.

## Design Philosophy

- **Minimalist**: Reduce visual clutter with whitespace for breathing room.
- **Dark/Light Themes**: With system preference detection.
- **Responsive**: Works well on desktop and large tablets.
- **Modular Layout**: Panels are resizable, collapsible, and dockable.
- **Keyboard Shortcuts & Command Palette**: Like VSCode for power users.
- **Accessible & Performant**: WCAG-compliant, fast-loading.

## Layout

- **Sidebar (Left)**: Object Explorer with tree structure for servers, databases, schemas, tables, etc.
- **Main Workspace (Center)**: Tabbed interface with SQL Editor, Table Designer, and Dashboard.
- **Inspector Panel (Right)**: Context-sensitive properties, indexes, constraints, permissions.
- **Footer**: Connection info, query execution time, notifications.

## Building

Ensure you have Rust installed. On Windows, install Visual Studio Build Tools with the C++ workload:

1. Download the Visual Studio Build Tools installer from https://visualstudio.microsoft.com/downloads/
2. Run the installer and select "Visual Studio Build Tools 2022"
3. In the installer, select the "Desktop development with C++" workload
4. Complete the installation

```bash
cargo build --release
```

## Running

```bash
cargo run
```

## Dependencies

- egui/eframe for UI
- postgres for database connectivity
- tokio for async operations