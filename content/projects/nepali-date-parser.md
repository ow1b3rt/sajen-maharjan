+++
title = "Nepali date parser"
summary = "A published JavaScript library for turning written Bikram Sambat dates into structured values."
topics = ["Programming Languages","Software Engineering"]
label = "Library"
status = "documented"
repo = "https://github.com/ow1b3rt/nepali-date-parser"
technologies = ["JavaScript","Bikram Sambat"]
category = "Calendar parsing"
+++

## Normalize the writing, then validate the date

A date written as `१८ बैशाख २०८३` contains the same fields as an equivalent numeric date. Before attempting a match, the parser normalizes Devanagari numerals and common separators. Separate pattern handlers cover year-first and day-first numeric forms, and named months in Nepali and Latin-script forms.

The Bikram Sambat entry point tries each applicable pattern and ranks the valid candidates by score. The result includes the year, month, day, matched pattern and source expression. Unmatched or invalid input returns `null`. [Parser entry point](https://github.com/ow1b3rt/nepali-date-parser/blob/main/index.js) · [Normalization code](https://github.com/ow1b3rt/nepali-date-parser/blob/main/normalize.js).

## Release

Version **1.0.1** is available as an ECMAScript module on npm. [View the package and usage examples](https://www.npmjs.com/package/nepali-date-parser/v/1.0.1).
