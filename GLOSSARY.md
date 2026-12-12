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

**預估工時 (Estimate)**:
The number of working hours a Work is expected to take. Derived from the Working Days in its date range whenever the dates change; the user may override it in between.
_Avoid_: 花費時間, spent time, duration, actual time

### Calendar

**放假 (Day Off)**:
A whole-day, inclusive date range on which no work is done, recorded so it is excluded from Estimates.
_Avoid_: Holiday (alone), leave, vacation

**國定假日 (Public Holiday)**:
A read-only Day Off declared by the government, downloaded rather than entered by the user; its reason is the holiday's name.
_Avoid_: National holiday, statutory holiday

**休假日 (Weekend)**:
Saturday or Sunday.

**工作天 (Working Day)**:
A date that is neither a Weekend nor covered by any Day Off. Worth 8 Working Hours.
_Avoid_: Business day

**工時單位 (Time Unit)**:
h, d, w, m, y, where 1d = 8h, 1w = 5d, 1m = 4w, 1y = 12m.
