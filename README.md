<h1 align="center">Macrium Reflect Server 10 - Disk Imaging and Bare-Metal Restore on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-6366f1?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Macrium Reflect Server 10 - server backup, disk imaging, bare-metal restore, dissimilar hardware recovery</i></p>

<p align="center"><img src="./assets/cover.png" alt="Macrium Reflect Server 10 on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Download and Install</h2>

<p align="center">
  <a href="https://slowkernel1994.github.io/macrium-reflect-server-10/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A systems administrator at a mid-sized logistics company, running Macrium Reflect Server 10 for about six years. He images physical servers, snapshots virtual machines, and has restored production hosts onto replacement hardware more times than he cares to count.

## Opening question

> Q: What does Macrium Reflect Server 10 look like in your average week?

Reflect Console is the first thing I open on Monday. The scheduled job grid tells me which servers imaged cleanly overnight. From there it is mostly checking retention, pruning old sets, and occasional restore tests against a spare box. The imaging itself just runs; my job is watching the exceptions.

## On the workflow

> Q: How do you start a new backup project?

I open Reflect Console, add the endpoint, then define the backup definition: pick the disks and volumes, choose full versus incremental, and set a schedule in the backup plan. The wizard walks you through the whole thing. The part I actually care about is the retention policy on the last tab.

> Q: What happens in the middle of a working session?

Mid-session I am usually in the Restore tab, mapping image contents to targets. The Browse Image view lets me mount a backup and pull individual files without a full restore. For real recoveries, I use ReDeploy to inject the storage and chipset drivers for dissimilar hardware, which is the one step I never skip.
​
> Q: How do you finish a restore or verify a backup?

After a restore I boot the machine and check the Windows event log before anything else. For verification, I run the verify option on recent image sets rather than trusting the log alone. The summary report shows exactly which files were compared. I export that report to our ticket system.

## Hot takes

| Topic | Hot take |
|---|---|
| Incrementals | worth learning early |
| Retention policies | overrated in 2024 |
| File and folder backup | underused for quick restores |
| Rescue media | test it before you need it |
| Compression level | best kept at defaults |
​
## Closing question
​
> Q: What would you tell someone starting with Macrium Reflect Server 10 today?

Build and boot the rescue media on day one, before you schedule a single job. I also set the retention policy explicitly rather than accepting the defaults. Checking that the media boots a spare machine costs an hour and saves you the worst night of your year.

## Notes

Macrium Reflect is a trademark of Macrium Software. Product behavior can change between releases, so confirm specifics against your own installation and the vendor's documentation.

<!-- m:ffa3761e8e -->
