---
id: US-013
title: Plan by what is delivered and see what is left before a release
type: US
relationships:
  - target: "ix://agent-ix/ix-board/FR-097"
    type: traces_to
  - target: "ix://agent-ix/ix-board/FR-098"
    type: traces_to
  - target: "ix://agent-ix/ix-board/FR-099"
    type: traces_to
  - target: "ix://agent-ix/ix-board/FR-100"
    type: traces_to
  - target: "ix://agent-ix/ix-board/FR-101"
    type: traces_to
  - target: "ix://agent-ix/ix-board/FR-102"
    type: traces_to
  - target: "ix://agent-ix/ix-board/FR-103"
    type: traces_to
---
# US-013: Plan by what is delivered and see what is left before a release

## Story

**As a** program owner planning a large piece of work that many tickets build together
**I want** each ticket to name what it delivers and what it needs, with milestones, targets and
releases that point at those deliverables
**So that** I can see what waits on what and why, what goes into a release and what is left
before it, whatever kind of process does the work.

## Acceptance Examples (Illustrative)

### US-013-EX-1: Start before the earlier wave closes

- **Given** a ticket of the second wave that needs only the agreed format of the import file
- **When** that format is agreed while other work of the first wave is still open
- **Then** the ticket is offered, and the rest of its wave still waits for the first wave's milestone

### US-013-EX-2: Several tickets finish one deliverable

- **Given** a deliverable "Import service" whose reader and writer are made by two tickets
- **When** the reader's ticket is done
- **Then** a ticket that needs the reader is released, and one that needs the whole service names
  the writer as what is left

### US-013-EX-3: What is left before the release

- **Given** a release that holds four deliverables, of which three are in place
- **When** I ask what is left
- **Then** I see the fourth, the ticket that delivers it, whether that ticket is queued, running or
  blocked, and what it waits on with the reason

### US-013-EX-4: Work that is not software

- **Given** a plan to open a training site, with deliverables "Lease signed", "Room fitted" and
  "First course approved"
- **When** the lease is signed
- **Then** the fitting work is released by the same rules, with no repository or build involved
