# EONE

> A desktop application for tracking surveying equipment, projects, and asset history.
>
> Built with Rust, egui and SQLite.

![Rust](https://img.shields.io/badge/Rust-stable-orange)
![SQLite](https://img.shields.io/badge/SQLite-3-blue)

---

## Overview

EONE is an equipment inventory and asset management application designed for companies that manage surveying equipment across multiple projects.

The application keeps track of:

- Equipment
- Brands
- Models
- Projects
- Asset Numbers
- Serial Numbers
- Device History

Unlike a spreadsheet, every important action is recorded as an event, allowing previous project assignments and status changes to be viewed later.

Originally developed for a real company to replace manual tracking.

---

## Features

### Device Management

- Add devices
- Assign brands and models
- Assign projects
- Asset Number tracking
- Serial Number tracking

### Project Management

- Create projects
- Store project location
- Move devices between projects

### Brand Management

- Create brands
- Create models for each brand

### Device History

Every important action is stored.

Examples:

- Device Created
- Status Changed
- Project Changed

Each event contains a timestamp.

---

## Built With

- Rust
- egui
- rusqlite
- chrono

---

## Database

SQLite is used as the storage backend.

Current entities:

- Brands
- Models
- Projects
- Devices
- Device Events

---

## Screenshots

> Coming soon.

---

## Roadmap

### v0.2

- [ ] Delete devices
- [ ] Search
- [ ] Sorting
- [ ] Better UI
- [ ] Statistics dashboard

### Future

- [ ] Organizations
- [ ] Device types bound to models
- [ ] Import / Export
- [ ] Backup system
- [ ] PDF reports
- [ ] Multi-user support
- [ ] Authentication

---

## Motivation

This project started as a way to solve a real-world inventory problem.

Instead of learning GUI development or SQLite through tutorials, I built an application that would actually be used. During development I learned:

- egui
- rusqlite
- SQLite schema design
- Desktop application architecture
- Persistent data management

---

## Building

Clone the repository

```bash
git clone https://github.com/YOUR_USERNAME/eone.git
cd eone
```

Run

```bash
cargo run
```

Release build

```bash
cargo build --release
```

---

## Status

Current version:

**v0.1.0**

The project is actively being developed.
