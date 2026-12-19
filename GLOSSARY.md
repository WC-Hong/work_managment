# Work Management

A personal desktop tool for scheduling one's own work: tracking each piece of work, breaking it into checklist items, and estimating effort around weekends, public holidays and personal leave.

## Language

### Work

**工作 (Work)**:
A unit of work the user schedules, with a name, a date range, an urgency, a status and an estimate.
_Avoid_: Task, job, project

**詳細工作內容 (Work Item)**:
A checklist entry belonging to one Work; may contain child Work Items, forming an ordered tree.
_Avoid_: Subtask, step, todo

**子工作 (Child Work Item)**:
A Work Item nested directly under another Work Item.
_Avoid_: Subtask

**順序 (Order)**:
The position of a Work Item among its siblings under the same parent.
_Avoid_: Index, rank

**已完成 (Done flag)**:
Whether a single Work Item is checked off. Independent of its parent, its children and the Work's Progress.
_Avoid_: Completed, finished

**緊急程度 (Urgency)**:
How pressing a Work is: urgent, high, normal or low. Defaults to normal.
_Avoid_: Priority, importance

**目前狀態 (Status)**:
Where a Work is in its lifecycle: TODO, In Process or Done. Defaults to TODO.
_Avoid_: State, stage

**進度百分比 (Progress)**:
How far a Work has advanced, from 0 to 100 percent, set by the user. Drives Status: 0 → TODO, 1–99 → In Process, 100 → Done.
_Avoid_: Completion, percent done

**完成日期 (Done Date)**:
The date a Work's Status last became Done; empty whenever the Work is not Done. Set by the app, never by the user.
_Avoid_: Finish date, completed at

**超時 (Overdue)**:
A Work whose Status is not Done and whose end date is before today. A Work that is Done is never Overdue, however late it finished.
_Avoid_: Late, delayed, 逾期

**預估工時 (Estimate)**:
The number of working hours a Work is expected to take. Derived from the Working Days in its date range whenever the dates change; the user may override it in between.
_Avoid_: 花費時間, spent time, duration, actual time

### Board

**工作板 (Board)**:
The view that shows every Work grouped by its Status.
_Avoid_: 工作版, kanban

**群組 (Group)**:
The part of the Board holding the Works of one Status. A Done Work whose Done Date is more than two weeks ago drops out of its Group.
_Avoid_: 欄, column, frame, lane

**卡片 (Card)**:
How a single Work appears inside a Group; a way of showing a Work, not a separate thing.
_Avoid_: Ticket, tile

### Gantt

**甘特圖 (Gantt)**:
The view that lays out, on a three-week calendar, every Work whose date range overlaps those weeks, regardless of Status.
_Avoid_: Timeline, schedule

### Calendar

**日曆 (Calendar)**:
The view that lays out, on a six-week month grid starting on Sunday, every Work and Day Off falling in those weeks.
_Avoid_: Month view, 月曆

### Days

**放假 (Day Off)**:
A whole-day, inclusive date range on which no work is done, recorded so it is excluded from Estimates.
_Avoid_: Holiday (alone), leave, vacation

**國定假日 (Public Holiday)**:
A read-only Day Off declared by the government, downloaded rather than entered by the user; its reason is the holiday's name.
_Avoid_: National holiday, statutory holiday

**自訂放假 (Personal Day Off)**:
A Day Off entered by the user, who may edit or delete it; any Day Off that is not a Public Holiday.
_Avoid_: 私人假日, leave

**休假日 (Weekend)**:
Saturday or Sunday.

**工作天 (Working Day)**:
A date that is neither a Weekend nor covered by any Day Off. Worth 8 Working Hours.
_Avoid_: Business day

**工時單位 (Time Unit)**:
h, d, w, m, y, where 1d = 8h, 1w = 5d, 1m = 4w, 1y = 12m.
