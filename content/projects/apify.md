+++
title = "APIfy"
summary = "An Express and PostgreSQL starter that discovers feature routes and assembles Drizzle schema exports."
topics = ["Software Engineering","Systems Engineering"]
label = "Backend starter"
status = "experimental"
repo = "https://github.com/ow1b3rt/APIfy"
technologies = ["Node.js","Express","PostgreSQL","Drizzle"]
category = "Backend engineering"
+++

## Add features without editing a central router

The Express entry point mounts a feature router under `/api`. At startup, the router scans feature directories in a stable order and imports each one’s route entry point. A feature supplies its mount path explicitly or uses its directory name. The loader rejects directories with duplicate route entry points and checks that an entry point exports a router function. [Feature loader](https://github.com/ow1b3rt/APIfy/blob/master/features/index.js).

## Assemble the matching database schema

The database setup has a separate schema-index generator. Development and migration commands invoke it before loading Drizzle so the database layer can see schemas from the installed features. The repository groups feature-specific handlers and repositories alongside shared request validation, user and role handling, and error formatting. [Schema generator](https://github.com/ow1b3rt/APIfy/blob/master/scripts/generateSchemaIndex.js).

## Distribution

The project is available as source with setup instructions and a PostgreSQL development configuration. Its package manifest names it `appify`.
