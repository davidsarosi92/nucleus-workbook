# Guide

How to work with Nucleus Workbook. In Hungarian: [guide.hu.md](guide.hu.md).

Words in **bold** are what the program itself says.

## A workbook

On the first page **New workbook** begins an empty one, **Open…** opens one you have. Under **Start from a template** there are some that
already compute: stock that counts itself from what came and went, orders with their totals, working time, money, tasks.

![An orders workbook begun from a template](screenshots/template.png)

A workbook is one file, ending in `.ncwb`. **File › Save** writes it where you say, and **File › Save by itself** does so after every change. If the
computer stops before you saved, the first page offers your work under **Not saved the last time**.

**File › Password…** locks the file. Nobody can open it without the password, and nobody can recover it, we neither: keep it somewhere safe.

## Columns

Each column holds one kind of thing. Its menu, the small arrow beside its name, has **What it holds…**: text, a number, a date, yes or no, or one of a list.
What does not fit is told at once.

- **Rules…**: whether it may be empty, the least and the greatest, what can be chosen. Under **Only what is in this column** you name a column
  of another sheet: then only what is there can be written, for instance a customer from the list of customers.
- **Bring over another column…** shows what belongs to it there, such as the customer's address.
- **Sort from the least**, **Filter…** and **Hide the column** change only what you see. **Views** keeps such a way of looking by a name.

## Formulas

Type `=` into a cell, then names of columns: `=Price * Quantity`. It can hold for the whole column, for new rows too. Names and functions are offered
as you type, and a click on a cell puts its column in. The `fx` beside the line above the sheet lists all functions with examples.

![A formula being written](screenshots/formula.png)

- What another sheet has: `=SUMIF(Orders[Customer], Name, Orders[Total])`. A name of several words stands in brackets: `[Unit price]`.
- **Sum below the column…** puts a sum, an average or a formula of your own under it.
- A cell that cannot be computed says why when you point at it. The others are computed all the same, and sums tell what was left out.
- For counting freely, cell by cell with `A1` and `B2`, there is **New calculation sheet**.

## What it looks like

The buttons above the sheet set letters, colours, borders and how numbers are written, for the cells, rows or columns selected. **Conditional formatting** colours cells or
whole rows where something holds, such as a due date that has passed. **Protection and calculation** locks cells, hides values, or leaves cells out of sums.

## From Excel and back

**File › Import into this workbook…** takes Excel, CSV and JSON files. Before anything comes in you see how it was read and what looks out of the ordinary. When the same file comes
again next month, only what differs changes. **File › Export…** writes Excel, CSV, JSON or SQL.

![A file before it is imported](screenshots/import.png)

**Data source…** shows a table of a database or another workbook as a sheet, and reads it again when you ask or by itself.

## Seeing the whole

- **Summary and chart** groups the rows: orders by month, stock by place. It follows the data.
- **Views › New sheet from what is seen…** makes a sheet of some rows and columns of another, such as the orders not paid yet. The rows are the same ones:
  what you write in one is in both. **Views › What this sheet shows…** changes which they are.
- **Form** shows one row at a time, easier to fill in. Under **More** it has **Arrange the form…**: what is in it, in which order, with headings and
  help of your own. Everybody who uses the workbook sees it so.
- **Labels and letters from rows** makes a label or a letter of each row.
- **File › Save as PDF…** and **File › Print…** put the sheet on paper.

![A sheet of some rows of another](screenshots/slice.png)

![A summary with its chart](screenshots/summary.png)

## The way back

**Undo** takes back what you did, many steps back. **File › Earlier states…** has how the workbook was before: look at one, go back to it, or see
**What changed** since, and take back single cells. **File › Compare with a file…** does the same with another file.

## Together

**File › Share…** lets others work in the same workbook. It stays on your computer, or on one of yours that is always on: there is no service of ours between.

1. Share it, then **Invite** somebody, choose what they may do, and send them the link. It works once, for 7 days. Send it so that nobody else sees it.
2. They choose **Join** on the first page and paste it.

![Who a workbook is shared with](screenshots/people.png)

Everybody sees changes at once. Without a connection all go on working, and it evens out later; if two people changed the same cell, the second one is asked.
**File › Who changed what…** tells who did what. While your computer is off, the others go on with their copies, but see each other's changes only when it is on again.

Roles: an **Owner** also decides who comes in, an **Editor** changes anything, a **Contributor** adds rows by the form, a **Reader** only looks.

## An assistant

**Assistant** beside the sheet answers questions about the data, writes formulas and proposes changes. It is off until you choose who answers: a provider with an API key of yours, or a
model on your own computer. It sees a workbook only if you allow it for that one, and never changes anything itself: you look at each proposal and accept it or not.
**Keep from assistants** in a column's menu keeps that column to yourself. With a provider, what it reads leaves your computer.

## On a phone and in a browser

It works the same there, with two differences. The workbooks are kept in the program itself: the first page lists them under **On this device** or **In this browser**. And what you
want elsewhere you send from there: **Download a copy** in a browser, **Send or save a copy…** on a phone.

On a phone, tap a cell to choose it, and once more to write into it. Hold a finger on it and move it to choose more, or let go for the menu.

A browser may clear what a page keeps, for instance when you delete its data: **Download a copy** of what matters. Use one tab at a time.

![An order on a phone, filled in by the form](screenshots/phone-form.png)

## When something goes wrong

The program says what happened and what can be done. What it does wrong itself, tell us: **About and licences › Report a problem**. Do not send
anybody's data with it; a few made-up rows that show it are better.
