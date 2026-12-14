# Late-part diagnosis: design-partner interview guide

**Status:** Draft guide for M01.01. It supports the [design-partner brief](M01-Design-Partner-Brief.md)
and fills the [baseline sheet](M01-Baseline-Measurement-Sheet.md). No interview has been recorded.

## Purpose and rules

The interview learns how a machine builder or automation integrator handles late-part incidents
today. It is not a sales call. Present the brief only at the end, and only if the person asks or the
screening criteria are met.

- Ask about specific past incidents, not opinions about a future product. "Walk me through the last
  time" is better than "Would you use".
- Mark each answer as a *fact* with an evidence reference, an *estimate* by the speaker, or an
  *opinion*.
- Ask for consent before taking notes. Store notes, recordings and evidence privately. Never commit
  names, organisations, prices or evidence to this public repository. Use a pseudonymous interview ID
  such as `INT-003`.
- Do not request safety-critical configuration, credentials or access to live systems.
- Allow 45 minutes. One person interviews and, where possible, a second person takes notes.

## Screening before the call

Proceed when all of these hold, and record any that are unknown:

1. The organisation builds or integrates conveyor-fed machines that are in service at customer sites.
2. The person handles, or is responsible for, service or engineering on those machines.
3. Parts that are late or missing at a downstream sensor cause faults, mis-sorts or stops.

## Questions

### A. Role and context (5 minutes)

1. What is your role, and who else is involved when a machine in the field reports a fault?
2. Which machine types are affected, and roughly how many are in service?
3. What controller, sensors and fieldbus or network do these machines use?

### B. The last incident (15 minutes)

4. Tell me about the most recent late-part incident. When was it, and how was it noticed?
5. Who was called, and what did they check first?
6. How long did it take to find the cause? What finally showed it?
7. Was it the report arriving late, the belt or part moving late, or something else? How did you
   know?
8. Did it need a repeat visit or come back later? What was different the second time?
9. Has the opposite diagnosis ever been made, for example a belt adjusted when the cause was
   reporting?

### C. Evidence that exists (10 minutes)

10. What records exist for such incidents: service tickets, alarm logs, controller traces, drive
    data or maintenance records? How long are they kept?
11. Where do event timestamps come from: the sensor, an input card, the controller scan or a server?
    Which clock sets them, at what resolution, and is the timestamp taken before or after the input
    filter?
12. What input filter times, scan or poll periods and network cycle times apply on these machines?
    Do the filter settings differ between the two sensors?
13. Is belt motion measured independently of the drive motor, for example with an encoder on an
    idler or a measuring wheel? Is its count latched at the sensor edge, or read in the controller
    scan? Is the drive roller speed measured, or only commanded? Is there a later detection point,
    such as a third sensor or the next station?
14. Could you share anonymised records for a few incidents under a confidentiality agreement?

### D. Frequency and cost (10 minutes)

Fill the [blank baseline](M01-Baseline-Measurement-Sheet.md#blank-baseline) privately during this
section. For each figure, ask how the person knows it and record the confidence. Do not ask for
rates, prices or margins here; collect rows 9, 10, 12 and 14 to 21 afterwards from records.

15. How often does this fault class occur across the machines in service?
16. For a typical incident, how many hours go to remote diagnosis, on-site diagnosis, repair and
    travel?
17. How many incidents need a visit at all, and how many need more than one?
18. Who pays for the visits: warranty, a service contract or billed time? Are any penalties passed
    to you?
19. How long is the customer's line down or degraded? Is the lost output made up later? Does the
    customer report the cost?

### E. Decisions and alternatives (5 minutes)

20. Who decides on spending to reduce service visits, and from which budget?
21. What has been tried already, such as longer timeouts, extra sensors, vendor tools or training?
22. What would you need to see before paying for an evidence review or a pilot?
23. What would make this problem not worth solving for you?

### Close

24. Who else should we speak to, in your organisation or at a customer?
25. Agree the next step: evidence to share, a follow-up session, or no further contact.

## Record after the interview

Complete this record in private storage within one working day.

| Field | Content |
|---|---|
| Interview ID and date | `INT-nnn`, date |
| Interviewer and note-taker | Names, kept privately |
| Organisation type and role | Machine builder or integrator; role title, without a name |
| Consent | Notes, recording and evidence sharing: agreed or refused |
| Screening result | Each criterion: met, not met or unknown |
| Recurring fault class | The fault class, how often it recurs and the evidence for that |
| Incident account | The last incident, in the interviewee's words where possible |
| Baseline fields | Row numbers filled, with evidence reference and confidence |
| Evidence offered or received | Private evidence references, such as `EV-nnn` |
| Buyer and budget holder | Role, and whether confirmed or assumed |
| Operator | Role of the engineer who runs the machine and supplies evidence, and of anyone who would operate it during a pilot; confirmed or assumed |
| Commitment signals | See below |
| Disqualifying findings | Against the uneconomic findings in the baseline sheet |
| Next step and owner | Agreed action and date |

### Commitment signals

Treat these as evidence of interest:

- Sharing real incident records or agreeing a date to do so.
- Introducing the budget holder or a colleague who handles the incidents.
- Agreeing to a paid review, or naming a budget and decision date.

Compliments, interest in future features and "send me something" are not evidence of interest
on their own. Record them, but do not count them towards the M01 decision.
