# 1. Plans live in docs/plans and stay after land

Status: accepted.

## Decision

Each change writes its plan to `docs/plans/<change>.md` before it is
built, named after the change. The plan stays in the repository once the
change lands, as the record of what the change set out to do and what its
tests prove. A plan is not rewritten after land; a later change writes its
own plan.

## Why

A reader of the repository can see why each change was made without access
to the tool that tracked the work. The plan travels with the code it
describes and is reviewed in the same pull request.

## What it rules out

Plans kept only outside the repository, and plans deleted or folded into
other docs when their change lands.
