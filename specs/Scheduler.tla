---------------------------- MODULE Scheduler ----------------------------
(***************************************************************************)
(* neverlight-pgtop's query scheduler: when each query neverlight-pgtop shows runs against the   *)
(* server it watches. The observer must never become the incident, so the *)
(* scheduler bounds what neverlight-pgtop costs the server however many panes show   *)
(* whatever queries, however slow the server is (#35).                    *)
(*                                                                         *)
(* Consumers (panes, the top bar, the Queries modal) want a query each, or *)
(* none. A query wanted by anyone has a timer; when it fires the query is *)
(* due, joins a FIFO queue once, and runs when one of Budget slots is      *)
(* free. The server answers a run with a result (fast or slow: cost sets  *)
(* the query's next interval) or the scheduler gives up on it at its       *)
(* deadline and cancels it. A run nobody wants any more is cancelled. A    *)
(* cancelled run keeps its slot until the server confirms it ended:        *)
(* until then its outcome is unknown and it may still be running.          *)
(*                                                                         *)
(* Abstractions, so TLC can check every behaviour:                         *)
(*  - Time: a query's timer just fires (Timer), at any point while it's   *)
(*    wanted; interval is "base" or "slow", the length is the             *)
(*    implementation's.                                                    *)
(*  - Sequence numbers: the implementation stamps each run with a seq and *)
(*    applies a result only if it's the query's latest. With at most one  *)
(*    run of a query on the server at once, latest-or-not is one bit: gen. *)
(*  - Results: only that one was delivered, not what it holds.             *)
(***************************************************************************)
EXTENDS Naturals, Sequences, FiniteSets

CONSTANTS
    Queries,    \* what can be run
    Consumers,  \* who shows results
    Budget,     \* runs the server may have from neverlight-pgtop at once
    NoQuery     \* a consumer wanting nothing (a model value)

ASSUME Budget \in Nat \ {0} /\ NoQuery \notin Queries

VARIABLES
    want,      \* [Consumers -> Queries \cup {NoQuery}]
    queue,     \* Seq(Queries): due, waiting for a slot, oldest first
    inflight,  \* set of runs the server may be executing
    gen,       \* [Queries -> {0, 1}]: the generation of the query's latest run
    due,       \* [Queries -> BOOLEAN]: the timer fired, not yet queued
    interval   \* [Queries -> {"base", "slow"}]: set by the query's own cost

vars == <<want, queue, inflight, gen, due, interval>>

Run == [q : Queries, gen : {0, 1}, state : {"running", "cancelling"}]

Wanted(q) == \E c \in Consumers : want[c] = q
InFlight(q) == \E r \in inflight : r.q = q
Queued(q) == \E i \in 1..Len(queue) : queue[i] = q
Without(s, q) == SelectSeq(s, LAMBDA x : x # q)

TypeOK ==
    /\ want \in [Consumers -> Queries \cup {NoQuery}]
    /\ queue \in Seq(Queries)
    /\ inflight \subseteq Run
    /\ gen \in [Queries -> {0, 1}]
    /\ due \in [Queries -> BOOLEAN]
    /\ interval \in [Queries -> {"base", "slow"}]

Init ==
    /\ want = [c \in Consumers |-> NoQuery]
    /\ queue = <<>>
    /\ inflight = {}
    /\ gen = [q \in Queries |-> 0]
    /\ due = [q \in Queries |-> TRUE]
    /\ interval = [q \in Queries |-> "base"]

(***************************************************************************)
(* A consumer switches to another query, or to none (a pane's query        *)
(* changes, a tab or the modal closes). A query nobody wants any more      *)
(* leaves the queue, and its running run is cancelled, in the same step.   *)
(***************************************************************************)
Switch(c, q) ==
    /\ q # want[c]
    /\ want' = [want EXCEPT ![c] = q]
    /\ LET old == want[c]
           dropped == old # NoQuery /\ ~\E d \in Consumers : want'[d] = old
       IN /\ queue' = IF dropped THEN Without(queue, old) ELSE queue
          /\ inflight' = IF dropped
                         THEN {IF r.q = old /\ r.state = "running"
                               THEN [r EXCEPT !.state = "cancelling"] ELSE r
                               : r \in inflight}
                         ELSE inflight
    /\ UNCHANGED <<gen, due, interval>>

\* The query's refresh time comes round. It does whether or not the last
\* run is still queued or on the server (a slow server, a short interval):
\* the scheduler, not the clock, keeps that from piling up.
Timer(q) ==
    /\ Wanted(q) /\ ~due[q]
    /\ due' = [due EXCEPT ![q] = TRUE]
    /\ UNCHANGED <<want, queue, inflight, gen, interval>>

\* Due and wanted, and not already queued or on the server (in any state):
\* it joins the queue once. This is both the dedup and the no-backlog guard.
Enqueue(q) ==
    /\ Wanted(q) /\ due[q] /\ ~InFlight(q) /\ ~Queued(q)
    /\ queue' = Append(queue, q)
    /\ due' = [due EXCEPT ![q] = FALSE]
    /\ UNCHANGED <<want, inflight, gen, interval>>

\* The oldest queued query runs when a slot is free. Cancelling runs hold
\* their slots: the server may still be executing them.
Dispatch ==
    /\ queue # <<>>
    /\ Cardinality(inflight) < Budget
    /\ LET q == Head(queue)
           g == 1 - gen[q]
       IN /\ gen' = [gen EXCEPT ![q] = g]
          /\ inflight' = inflight \cup {[q |-> q, gen |-> g, state |-> "running"]}
    /\ queue' = Tail(queue)
    /\ UNCHANGED <<want, due, interval>>

\* The server answers: the run's cost sets the query's next interval, and
\* the result is shown if it is the query's latest run. A refresh that came
\* due while it ran is satisfied by it: the next waits a full interval.
Complete(r, slow) ==
    /\ r \in inflight /\ r.state = "running"
    /\ inflight' = inflight \ {r}
    /\ interval' = [interval EXCEPT ![r.q] = IF slow THEN "slow" ELSE "base"]
    /\ due' = [due EXCEPT ![r.q] = FALSE]
    /\ UNCHANGED <<want, queue, gen>>

\* The run passed its deadline: the consumers are told it timed out, the
\* scheduler asks the server to cancel it, and the query backs off.
Timeout(r) ==
    /\ r \in inflight /\ r.state = "running"
    /\ inflight' = (inflight \ {r}) \cup {[r EXCEPT !.state = "cancelling"]}
    /\ interval' = [interval EXCEPT ![r.q] = "slow"]
    /\ UNCHANGED <<want, queue, gen, due>>

\* The server confirms a cancelled run ended (cancelled, or it finished
\* first: its result is discarded either way). Only now is its slot free.
Confirm(r) ==
    /\ r \in inflight /\ r.state = "cancelling"
    /\ inflight' = inflight \ {r}
    /\ due' = [due EXCEPT ![r.q] = FALSE]
    /\ UNCHANGED <<want, queue, gen, interval>>

\* A result or a timeout reaches q's consumers.
Delivered(q) ==
    \E r \in inflight : r.q = q /\ (\E slow \in BOOLEAN : Complete(r, slow) \/ Timeout(r))

\* The server's answer about q's run, of any kind.
Answer(q) ==
    \E r \in inflight : r.q = q /\ ((\E slow \in BOOLEAN : Complete(r, slow)) \/ Timeout(r) \/ Confirm(r))

Next ==
    \/ \E c \in Consumers, q \in Queries \cup {NoQuery} : Switch(c, q)
    \/ \E q \in Queries : Timer(q) \/ Enqueue(q) \/ Answer(q)
    \/ Dispatch

(***************************************************************************)
(* Fairness: timers fire, the scheduler acts, and the server eventually    *)
(* answers each run (statement_timeout guarantees it does). Consumers owe  *)
(* nothing: they may switch forever, or never.                             *)
(***************************************************************************)
Fairness ==
    /\ \A q \in Queries : WF_vars(Timer(q)) /\ WF_vars(Enqueue(q)) /\ WF_vars(Answer(q))
    /\ WF_vars(Dispatch)

Spec == Init /\ [][Next]_vars /\ Fairness

---------------------------------------------------------------------------
(* The scheduler's invariants (#35). *)

\* 1. neverlight-pgtop never has more than Budget runs on the server, counting those
\*    cancelled but not confirmed.
BoundedConcurrency == Cardinality(inflight) <= Budget

\* 2. Consumers of the same query share its run: never two at once.
NoDuplicateRun == \A r1, r2 \in inflight : r1.q = r2.q => r1 = r2

\* 4. A query is queued at most once, never while on the server, and so the
\*    queue never outgrows the number of queries.
NoBacklog ==
    /\ \A i, j \in 1..Len(queue) : i # j => queue[i] # queue[j]
    /\ \A i \in 1..Len(queue) : ~InFlight(queue[i])
    /\ Len(queue) <= Cardinality(Queries)

\* 6. Nothing nobody wants is queued or left running: dropping the last
\*    consumer cancels it.
UnwantedIsCancelled ==
    /\ \A i \in 1..Len(queue) : Wanted(queue[i])
    /\ \A r \in inflight : r.state = "running" => Wanted(r.q)

\* 7. Every run on the server is its query's latest, so a result applied is
\*    never older than one already shown.
NeverSuperseded == \A r \in inflight : r.gen = gen[r.q]

\* 3. A query's interval changes only when its own run answers or times
\*    out: one query's cost never slows another.
IntervalIsOwn ==
    [][\A q \in Queries :
        interval'[q] # interval[q] =>
            \E r \in inflight : r.q = q /\ r.state = "running" /\ r \notin inflight']_vars

\* 5. Fairness: a query that stays wanted (from some point on: nobody
\*    wants anything initially) gets results or timeouts forever, whatever
\*    else is wanted.
EveryWantedQueryRefreshes ==
    \A q \in Queries : <>[]Wanted(q) => []<><<Delivered(q)>>_vars

\* 6. No slot leaks: every run leaves the server.
EveryRunEnds == \A q \in Queries : InFlight(q) ~> ~InFlight(q)
===========================================================================
