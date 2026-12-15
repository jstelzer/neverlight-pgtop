---------------------------- MODULE Reconnect ----------------------------
(***************************************************************************)
(* How neverlight-pgtop's pool gets connections while the server comes and goes      *)
(* (#66): RDS Proxy closing idle clients, a failover, a restart, a         *)
(* credential running out. The observer must never become the incident,   *)
(* so a server that's down or coming back up sees at most one connect      *)
(* attempt from neverlight-pgtop at a time, spaced by a backoff that only grows while *)
(* the server stays away, and no query runs on a connection whose session  *)
(* limits haven't been checked.                                            *)
(*                                                                         *)
(* Callers are runs needing a connection. One takes an idle pooled        *)
(* connection if there is one; otherwise it connects, if the link allows: *)
(* while connected, any time (one attempt at a time); while down, only    *)
(* once the backoff has run out, and that one attempt is the probe. A new *)
(* connection's limits are verified before the caller gets it. A failed   *)
(* connect or verification takes the link down and the backoff up a       *)
(* level. neverlight-pgtop learns the server went away only by failing to connect:   *)
(* a query on a dead connection just fails, and the pool drops it.        *)
(*                                                                         *)
(* Abstractions, so TLC can check every behaviour:                         *)
(*  - Time: the backoff's timer just fires (Ready); its length is level's *)
(*    and the implementation's (doubling to a cap, with jitter).          *)
(*  - The server: up, down, or "unlimited": back without neverlight-pgtop's limits   *)
(*    (a pooler that drops startup options). Any change is a restart: it  *)
(*    kills every connection.                                              *)
(*  - A caller refused while the link is down does nothing (a stutter):   *)
(*    its run fails at once, without touching the network.               *)
(***************************************************************************)
EXTENDS Naturals, FiniteSets

CONSTANTS
    Callers,    \* runs wanting a connection
    PoolSize,   \* connections the pool may hold
    MaxLevel    \* the backoff's cap, as a level

ASSUME PoolSize \in Nat \ {0} /\ MaxLevel \in Nat \ {0}

VARIABLES
    server,  \* "up", "down" or "unlimited"
    link,    \* "connected" or "down": what neverlight-pgtop believes
    level,   \* backoff level: 0 when connected, 1..MaxLevel when down
    ready,   \* the backoff ran out: one probe may go
    caller,  \* [Callers -> {"idle", "connecting", "verifying", "querying"}]
    conn,    \* [Callers -> {"none", "verified", "unverified", "dead"}]: a querying caller's
    idle     \* idle verified connections in the pool

vars == <<server, link, level, ready, caller, conn, idle>>

Attempting == {c \in Callers : caller[c] \in {"connecting", "verifying"}}
Querying == {c \in Callers : caller[c] = "querying"}
Live == idle + Cardinality(Querying) + Cardinality(Attempting)
Min(a, b) == IF a < b THEN a ELSE b

TypeOK ==
    /\ server \in {"up", "down", "unlimited"}
    /\ link \in {"connected", "down"}
    /\ level \in 0..MaxLevel
    /\ ready \in BOOLEAN
    /\ caller \in [Callers -> {"idle", "connecting", "verifying", "querying"}]
    /\ conn \in [Callers -> {"none", "verified", "unverified", "dead"}]
    /\ idle \in 0..PoolSize

Init ==
    /\ server = "up"
    /\ link = "connected"
    /\ level = 0
    /\ ready = FALSE
    /\ caller = [c \in Callers |-> "idle"]
    /\ conn = [c \in Callers |-> "none"]
    /\ idle = 0

\* The link goes down, or further down: the backoff grows to its cap and
\* starts over.
Fail ==
    /\ link' = "down"
    /\ level' = Min(level + 1, MaxLevel)
    /\ ready' = FALSE

\* A caller takes an idle pooled connection: verified when it was made.
Take(c) ==
    /\ caller[c] = "idle" /\ idle > 0
    /\ caller' = [caller EXCEPT ![c] = "querying"]
    /\ conn' = [conn EXCEPT ![c] = "verified"]
    /\ idle' = idle - 1
    /\ UNCHANGED <<server, link, level, ready>>

\* No idle connection and room in the pool: connect, if no other attempt
\* is in flight and the link allows it. Down, this is the probe, and it
\* uses up the backoff's timer.
StartConnect(c) ==
    /\ caller[c] = "idle" /\ idle = 0 /\ Live < PoolSize
    /\ Attempting = {}
    /\ link = "connected" \/ ready
    /\ caller' = [caller EXCEPT ![c] = "connecting"]
    /\ ready' = FALSE
    /\ UNCHANGED <<server, link, level, conn, idle>>

\* The server took the connection: now its limits are checked.
Connected(c) ==
    /\ caller[c] = "connecting" /\ server # "down"
    /\ caller' = [caller EXCEPT ![c] = "verifying"]
    /\ UNCHANGED <<server, link, level, ready, conn, idle>>

ConnectFails(c) ==
    /\ caller[c] = "connecting" /\ server = "down"
    /\ caller' = [caller EXCEPT ![c] = "idle"]
    /\ Fail
    /\ UNCHANGED <<server, conn, idle>>

\* The limits are in force: the caller runs its query on the connection,
\* and the link is up again.
VerifyOk(c) ==
    /\ caller[c] = "verifying" /\ server = "up"
    /\ caller' = [caller EXCEPT ![c] = "querying"]
    /\ conn' = [conn EXCEPT ![c] = "verified"]
    /\ link' = "connected"
    /\ level' = 0
    /\ ready' = FALSE
    /\ UNCHANGED <<server, idle>>

\* The limits aren't in force (or the server went away mid-check): the
\* connection is closed, never used, and the link goes down.
VerifyFails(c) ==
    /\ caller[c] = "verifying" /\ server # "up"
    /\ caller' = [caller EXCEPT ![c] = "idle"]
    /\ Fail
    /\ UNCHANGED <<server, conn, idle>>

\* The query ends (or fails, on a dead connection); a live connection goes
\* back to the pool.
QueryEnds(c) ==
    /\ caller[c] = "querying"
    /\ caller' = [caller EXCEPT ![c] = "idle"]
    /\ conn' = [conn EXCEPT ![c] = "none"]
    /\ idle' = IF conn[c] = "dead" THEN idle ELSE idle + 1
    /\ UNCHANGED <<server, link, level, ready>>

\* The backoff runs out.
Ready ==
    /\ link = "down" /\ ~ready
    /\ ready' = TRUE
    /\ UNCHANGED <<server, link, level, caller, conn, idle>>

\* The server goes away, comes back, or comes back without the limits:
\* every connection it had is gone.
Restart(s) ==
    /\ s # server
    /\ server' = s
    /\ idle' = 0
    /\ conn' = [c \in Callers |-> IF caller[c] = "querying" THEN "dead" ELSE conn[c]]
    /\ UNCHANGED <<link, level, ready, caller>>

Next ==
    \/ \E c \in Callers :
        Take(c) \/ StartConnect(c) \/ Connected(c) \/ ConnectFails(c)
        \/ VerifyOk(c) \/ VerifyFails(c) \/ QueryEnds(c)
    \/ Ready
    \/ \E s \in {"up", "down", "unlimited"} : Restart(s)

(***************************************************************************)
(* Fairness: the backoff's timer fires, callers keep wanting connections  *)
(* (some query is always due), connects and checks finish (each has a     *)
(* timeout), and queries end (statement_timeout). The server owes nothing: *)
(* it may restart forever, or never.                                       *)
(***************************************************************************)
Fairness ==
    /\ WF_vars(Ready)
    /\ WF_vars(\E c \in Callers : StartConnect(c))
    /\ \A c \in Callers :
        /\ WF_vars(Connected(c)) /\ WF_vars(ConnectFails(c))
        /\ WF_vars(VerifyOk(c)) /\ WF_vars(VerifyFails(c))
        /\ WF_vars(QueryEnds(c))

Spec == Init /\ [][Next]_vars /\ Fairness

---------------------------------------------------------------------------
(* The link's invariants (#66). *)

\* 1. At most one connect attempt in flight, ever: no storm when the
\*    server comes back to many panes due at once.
OneAttempt == Cardinality(Attempting) <= 1

\* 2. No query runs on a connection whose limits weren't checked.
NoQueryUnverified == \A c \in Querying : conn[c] \in {"verified", "dead"}

\* 3. neverlight-pgtop never holds more connections than the pool's size.
BoundedPool == Live <= PoolSize

\* The level says where the link is.
LevelIsLink == (link = "connected") <=> (level = 0)

\* 4. While the link stays down, the backoff never shrinks.
BackoffNeverShrinks == [][link = "down" /\ link' = "down" => level' >= level]_vars

\* 5. Down, a connect waits for the backoff: nothing touches the server
\*    before its timer runs out.
ProbeWaits ==
    [][\A c \in Callers :
        (link = "down" /\ caller[c] = "idle" /\ caller'[c] = "connecting") => ready]_vars

\* 6. A server that's back, with the limits, is reconnected to, unless it
\*    goes away again first.
Recovers == (link = "down" /\ server = "up") ~> (link = "connected" \/ server # "up")
===========================================================================
