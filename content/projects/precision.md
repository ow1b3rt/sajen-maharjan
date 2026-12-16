+++
title = "Precision Document Intelligence"
summary = "A document translation workspace that turns scanned PDFs and images into reviewable Word files."
topics = ["Artificial Intelligence","Software Engineering"]
label = "Prototype"
status = "prototype"
repo = "https://github.com/ow1b3rt/precision-doc-intelligence"
technologies = ["Python","PostgreSQL","DOCX"]
category = "Document engineering"
+++

## Produce an editable translation

The Python pipeline accepts an authorized PDF or converts supported images into a PDF. It produces an editable Word document and can run a second pass that compares the draft against the original. With verification enabled, it saves the initial draft before starting that pass so it remains available if review fails. Local post-processing applies calendar conversion rules and flags names that require review. [DOCX pipeline](https://github.com/ow1b3rt/precision-doc-intelligence/blob/main/main.py)

## Review and deliver documents

The web application organizes original uploads and Word versions in student workspaces. It supports reviewing how pages are grouped, running translations in the background, previewing Word versions, and downloading approved files individually or as a ZIP. [Web application workflow](https://github.com/ow1b3rt/precision-doc-intelligence#web-application)
