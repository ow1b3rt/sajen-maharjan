+++
title = "OwlOS"
summary = "A 16-bit x86 boot image that loads a small command shell through the BIOS."
topics = ["Operating Systems","Systems Engineering"]
label = "Systems experiment"
status = "experimental"
repo = "https://github.com/ow1b3rt/OwlOS"
technologies = ["x86 assembly","NASM","QEMU"]
category = "Boot and operating systems"
+++

## From boot sector to shell

The local checkout assembles a 1.44 MiB floppy image with a 512-byte boot sector followed by the kernel. On entry, the boot sector normalizes its segment registers and saves the BIOS drive number. It reads the kernel from the following sectors, retries a failed disk read, and checks a signature before jumping to the kernel.

The local kernel uses BIOS keyboard and display calls. Its shell edits a bounded line buffer, splits the command name from its arguments and dispatches through a table of handlers. The implemented commands include help, echo, clearing the screen, reboot and halt.

## Scope and source

This experiment focuses on the boundary between firmware and an early kernel. Both stages run in 16-bit real mode and depend on BIOS services. The local Makefile defines a NASM build and a QEMU run target. The shell described here was inspected in the local working tree. The linked public repository contains the earlier bootloader revision.
