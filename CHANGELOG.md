# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Added the std host of the io-random request, carved out of io-free-hosts' `random` module: `RandomHost`, serving `RandomBytes` from the operating system's secure source (getrandom), through io-free's `Serve` and `ServeAsync`, a failing source answered `RandomError::Failed`.

  Paths `io_free_hosts::random` become `io_random_std`: the crate root exports `Module<'a>` and `Slot` (`io_random::RandomSlot`), so a catalogue reads `random: io_random_std;`. The crate has no cargo feature.
