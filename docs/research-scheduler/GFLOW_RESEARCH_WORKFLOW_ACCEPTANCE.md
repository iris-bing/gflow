# GFlow Research Workflow — Integration & Acceptance

Date: 2026-12-14
Release under test: Research.2 (`1e4d262da3dd0b79f4a8bd97a71dff2a4d83ccb9`)

## Decision

**NO-GO for complete GPU workflow acceptance.** Local runtime execution was
verified within the authorized supervised scope, but the preregistered ACC-E1
acceptance gate was not met. Remote GPU acceptance, Claude Code continuation,
full MCP integration and unattended research remain **NOT VERIFIED**.

## Scope and safety

One local RTX 3060 job was authorized, with a five-minute per-job limit and a
15 GPU-minute cumulative budget. One job was submitted; no remote GPU, paid
API, large model, production service, scheduler configuration, source code or
Mojito change was made. The observed runtime was about 8 seconds, well within
the budget. No second GPU job was submitted.

## Evidence summary

- Scheduler-local Job 8 reached `Finished (CD)`.
- Requested and allocated GPUs were `1/1`; the scheduler recorded GPU index 0
  and the result named an RTX 3060.
- The runner exit code recorded by the daemon was 0.
- The result artifact checksum was
  `d67586858c8f00f6d955f5eb4d3b6729f6d51865664e3464487309ba4011b740`.
- Post-completion checks showed the allocation released and no compute process.
- No host-side GPU process sample was captured during execution. This leaves
  the preregistered physical-observation gate unmet.

## Acceptance findings

ACC-E1 preregistered both `torch.allclose(rtol=1e-5, atol=1e-4)` and a
separate maximum-absolute-error bound of `<= 0.0001`. The recorded result had
`passed=true` for the relative-tolerance test but a maximum absolute error of
`360448.0`; therefore the separate P1 bound is refuted. The result is not
scientific evidence for an external claim.

A fresh Codex Agent A session could not submit because its nested sandbox
failed while creating a log on a read-only filesystem. The authorized operator
performed the single submission, and this is recorded as an operator fallback,
not as Agent A execution. A fresh Codex Agent B session recovered Job 8 from
the Notebook run record and durable scheduler records without resubmitting,
cancelling or rerunning it. This demonstrates same-client record recovery, not
cross-client Claude handoff. Claude Code discovery produced no usable
transcript, so Claude continuation is not verified.

Previously accepted GFlow evidence covers cancellation, timeout, durable logs,
SSH reconnection and fail-closed unknown state; no new failure/cancel/timeout
jobs were created in this acceptance.

## Supported scope

The evidence supports supervised local GFlow runtime execution and
same-client recovery from durable records. It does not support remote GPU
handoff, independent Claude execution, complete MCP Agent integration,
unattended research, or a scientific correctness claim.

## Reproduction record

The experiment design and preregistered decision rule are retained in the local
acceptance evidence. The public materials intentionally omit private host
paths, GPU UUIDs, raw logs, credentials and private resource configuration.

## Targeted correction, 2026-12-14 local time

The preceding ACC-E1 decision stands. This addendum concerns one separately authorized attempt, ACC-E2-R1-A1.

### Why Job 8 could pass allclose and fail P1

The script multiplies a float32 arange matrix by its column-reversed copy. Inputs span 0 to 65535. CPU replay with exact float64 integer products gave outputs from 1423278080 to 551162314880. Near the upper end one float32 step is 65536. The recorded difference 360448 equals 5.5 such steps. CPU float32 alone differed from the exact reference by up to 329856 (maximum relative error 1.54e-6). Product rounding and summation order can matter at this scale.

The script compared CPU to GPU using an elementwise bound of 0.0001 + 0.00001 times the absolute GPU value. At 5.51e11 that allows about 5.51 million. The observed true result bounds relative error against the GPU to approximately 1e-5. The exact historical maximum relative difference, location and TF32 setting are unrecoverable because matrices and precision flags were not saved. Current CPU diagnostic environment reported highest precision and TF32 disabled. Scale mismatch explains the incompatible verdicts. No specific GPU kernel fault is established. The script only tested allclose for its exit status, omitting the separately frozen P1 absolute bound. P2 also lacked a live process sample.

### Frozen replacement test

Private project revision `19bef8de390011740b4cb446cd28cf134e4aadb9` records the December 15 freeze at 04:08:16 UTC, committed at 04:08:38 UTC before submission. Design SHA-256 `e3353f6c352ca40fe34f6878149e8c57da8db632d16011d58b8c114a30e8d804`. Synthetic script SHA-256 `c4fd8adc79048e82599067b3f215403798e9e9236e6da6987c528cf35b1199ef`.

With seed 20261215, two 1024-square matrices contain k/16 for k from 1 to 16. For 256 cyclic row shifts, every positive partial sum has denominator 256 and numerator at most 262144. Float32 represents these exactly. The frozen limits for both maximum absolute and relative error were zero against a CPU float64 reference. The CPU preflight accepted the correct matrix and rejected a single +1/256 error, truncated shape, NaN and infinity. Reference range was 255.7578125 to 324.85546875.

### Observed execution and recovery

Desktop Codex 0.177.4 reproduced the original log EROFS directly in its default sandbox. A project-local XDG data root exposed the next read-only lock boundary. Loopback was isolated too. The host CLI opened its daily log and reached the scheduler with ordinary per-command approval. A nested CLI is unnecessary to reproduce the failure. A fresh native Desktop agent used those approved tools, checked availability and submitted Job 9 exactly once. No operator fallback or global permission changes.

Local Research.2 recorded one exclusive GPU 0, 300 s limit, Running at 04:09:30.885 UTC, Finished at 04:09:39.784, runner exit 0. The payload reported CUDA available, RTX 3060, cuda:0, PyTorch 2.10.0+cu126, CUDA 12.6, float32, TF32 off. The synchronized interval lasted 1.869 s. In 23 full host samples the compute PID matched the payload and device, and the payload parent matched the durable runner. Device memory ranged from 1261 to 1351 MiB. Sampled utilization remained 0%, so these readings cannot quantify compute load.

All 256 finite products matched exactly. CPU recomputation independently confirmed all entries of the retained last matrix. Other products have per-product metrics only. Result SHA-256 `201b1a286252bb7f83383899f0c8b923a80fe5a3be32349502fb07b9fb8a0695`. The queue had one matching job, the GPU returned to idle and no compute process remained. Combined observed allocation time for Jobs 8 and 9 was about 16.91 of 900 seconds.

The Notebook row was saved at 04:09:35.728 while Running. Agent A completed at 04:09:40.599, about 0.815 s after Finished. Survival across submitter exit remains unverified. No retry or additional job was authorized.

### Independent continuation and decision

Claude Code 2.1.346 (Pro subscription) found the Notebook, shared note, research skill files and guide in a read-only discovery session. The previous silent invocation remains unexplained. A separate fresh session received the experiment name and recovery duties without the job number, conversation or results. It recovered Job 9, queried live status, queue, job and log, checked both hashes and 23 host samples, and updated the experiment and status. Exit 0. Five ancillary shell requests were denied. The reviewer separately verified release, the final matrix, diff and both original Notebook validators (normal and strict, zero warnings). Later device memory returned to its pre-payload level. The frozen Toolkit and skills checkout remained clean.

| Scope | Verdict |
|---|---|
| Local GPU Scheduling | PASS |
| Native Agent Submission | PASS |
| GPU Numerical Correctness | PASS for ACC-E2, FAIL for ACC-E1 acceptance |
| Notebook Binding | PASS |
| Asynchronous Continuation across Agent A exit | NOT VERIFIED |
| Cross-Client Continuation | PASS for completed job recovery |
| Remote GPU Workflow | NOT VERIFIED |

**Partial acceptance.** ACC-E2 met both engineering predictions. The full local workflow remains unverified across Agent A exit. No conclusion on autonomous use, complete MCP integration or external scientific validity.

## ACC-E3 preparation and authorization gate

2026-12-15 UTC. This conversation still runs under ChatGPT Desktop. A separate Terminal CLI was present. Its execution privileges and actual exit have not been tested. No nested agent was started.

Read-only SSH discovery verified Research.2 with process execution, a single permitted Blackwell device and an idle queue. The selected personal Python 3.11 environment imports PyTorch 2.14.1+cu130 with sm_120 support. CUDA compilation tools 13.0 are available. No installation was needed. A one-shot observer probe found no matching job.

Frozen at 04:36:56 UTC. Synthetic script SHA-256 `1ee5e56d21ad8564b0a037e369556ac480cc514f72771c70f83eebf2dc3e80e7`. Private design SHA-256 `9723d64c97b5eff36533dece9eff103df4ac645f6145a1690dcc80f1a273efb0`. Seed 20261216, 2048-square inputs k/16 for k=1 through 16. The largest partial sum numerator is 524288 over denominator 256. Require finite float32 outputs with TF32 off and zero absolute and relative error against the permuted float64 reference. Test cyclic row and column shifts for 60 seconds of active comparisons or 65536 products, minimum 256. Recompute the last matrix independently. Local and remote CPU controls accepted the reference and rejected a +1/256 perturbation, wrong shape, NaN and infinity. Both produced reference range 527.83984375 to 630.53125.

Require one authorized job, runner and payload linkage, matching device and compute PID during the synchronized interval, independently verified artifacts, successful terminal state and release. Record the Notebook row before submitter exit. A local pidfd observer must initiate a fresh query after detecting exit and see Queued or Running before completion. Detection bounds the exit time. Require subsequent independent Claude recovery without resubmission. No timestamps or results are available for these steps yet.

| Scope | Preparation verdict |
|---|---|
| Local GPU Workflow | PASS within accepted ACC-E2 completed-job scope |
| Independent Terminal Codex | BLOCKED in current Desktop session |
| Remote GPU Scheduling | NOT VERIFIED |
| Remote GPU Numerical Correctness | NOT VERIFIED |
| Asynchronous Continuation | NOT VERIFIED |
| Cross-Client Continuation | PASS for local completed job only, remote NOT VERIFIED |
| Notebook Binding | PASS locally, remote NOT VERIFIED |
| Resource Discovery | PASS |

Both original validators passed with zero warnings after correcting the stale question entry. ACC-E1 remains NO-GO. No GPU job submitted in this phase. Proposed one remote job with a 300-second total cap requires explicit owner approval. No claim of unattended operation, complete MCP integration, reboot persistence or unified scheduling. Independent human review remains pending.

## ACC-E3 recovery audit, 2026-12-15 04:50–04:51 UTC

**BLOCKED pending independent review.** The owner approved one remote attempt after preparation. The subsequent recovery instruction prohibited new submissions. This audit made no submission, repeated no experiment and consumed zero GPU time.

The configured Research.2 process scheduler was active. CLI history and two Jobs API snapshots showed 16 historical entries, all terminal. The latest was an unrelated CPU handoff. Neither experiment name nor script identifier appeared in the job records or four retained daemon logs. The Notebook Runs table was empty. No watcher record or ACC-E3 artifact directory was present in the project. These checks establish no recoverable attempt on this instance within the observed history. They cannot exclude records outside that scope.

The design, payload and observer matched the frozen SHA-256 values. The preflight CPU controls remain valid for preparation only. There was no job-specific output to retrieve, no matrix to check and no payload PID to correlate with a GPU. Neither P1 nor P2 can be assessed. No ordered sequence of Notebook binding, submitter exit, post-exit live observation and completion could be reconstructed. This was a Codex audit. Fresh Claude recovery of a remote job remains unverified.

| Scope | Decision |
|---|---|
| Resource discovery | PASS |
| Local GPU workflow | PASS within the prior completed-job scope |
| Independent Terminal submission | BLOCKED |
| Remote job and artifact recovery | BLOCKED |
| Remote GPU scheduling and numerical correctness | NOT VERIFIED |
| Asynchronous continuation | NOT VERIFIED |
| Cross-client continuation and Notebook binding | PASS locally for ACC-E2 only, remote NOT VERIFIED |

The original normal and strict Notebook validators each reported zero warnings. The frozen experiment records remain unchanged. No conclusion about scheduler failure, remote execution success or asynchronous survival follows from an absent record. The combined acceptance remains open for the Technical Supervisor.

## ACC-E3 supervised remote execution, 2026-12-15 UTC

The owner authorized Desktop Codex as Agent A before execution and made client-exit survival optional for supervised acceptance. This supersedes the earlier blocked snapshot. The original Terminal and pidfd conditions of P2 remain unverified. The frozen numerical test and its limits did not change.

### One remote submission

The Research.2 service was active. Its allowlist contained only the selected GPU, idle with no compute process. The 16 existing records were terminal and none matched this experiment. The staged script matched the frozen SHA-256. Desktop Codex submitted one exclusive job with a 300-second limit, zero retries and no retry parent. The queue and daemon each recorded a single ACC-E3 job.

| UTC | Event |
|---|---|
| 05:20:49.700 | Remote Job 17 created |
| 05:20:49.787 | Running with one requested GPU, physical index 2 |
| 05:20:51.975 | Synchronized computation began |
| 05:21:01.101 | Notebook Runs row persisted during execution |
| 05:21:34.408 | Synchronized computation ended |
| 05:21:38.082 | Durable runner reported exit 0 without a signal |
| 05:21:38.085 | Finished |
| 05:22:19 | GPU idle, 0 MiB used, no compute process or residual runner |

### Physical and numerical evidence

The host observer used the frozen sampling function without the Terminal exit detector. All 26 complete samples inside the 42.433-second calculation interval matched the assigned device UUID and the payload PID. The payload parent matched the runner in the daemon log. Device memory ranged from 903 to 967 MiB and sampled utilization from 3% to 92%. The sole visible RTX PRO 6000 Blackwell appeared as cuda:0 to PyTorch 2.14.1+cu130. The host index was 2.

The job reached the fixed cap of 65,536 products before the 60-second compute limit. Each comparison required finite 2048-square float32 output with TF32 disabled and zero absolute and relative errors against the float64 reference. Any failed check would have stopped the loop. All five control outcomes matched the design. Only the last product was retained. Independent CPU verification shifted the integer inputs by 2047 rows and 31 columns before float64 multiplication, divided by 256 and confirmed exact equality for all 4,194,304 stored entries.

The retrieved log and artifacts matched the remote hashes. The JSON also matched the final log record. SHA-256 values follow.

- Result JSON `f9f7b5837c6dad814fb765eed4599b753db33c5ccd05be3c831f71aedca3250d`
- Final matrix (16,777,216 bytes) `06b1e2bda202444cac6b89a3be1170c85522ce76ba4dcc36b846505e37574053`

Remote running time was 48.298 seconds of 300 authorized GPU-seconds. This is a synthetic engineering result only.

### Cross-client review and verdict

A new nonpersistent Claude Code session received the experiment name, recovery duties and read-only command syntax without the earlier dialogue, results or job number in the task prompt. SSH permissions were scoped to queue, inventory and the existing job's show/log operations. Claude used the Notebook row, queried the remote job and log at 05:22:20–21 UTC, verified the local copies against live output, reviewed the host observations and updated the record. It saw one matching submission. Claude relied on the retrieved daemon extract for exit and ancestry, and on the Desktop reviewer's independent CPU reconstruction. Three local inspection commands were denied. The Desktop reviewer verified the frozen diff and Toolkit checkout and ran both original validators. Both initially flagged the missing outcomes heading and passed with zero warnings after the outcomes table was added.

| Capability | Final evidence |
|---|---|
| Local GPU workflow | PASS within ACC-E2 scope. ACC-E1 remains NO-GO |
| Resource discovery and remote scheduling | PASS |
| Desktop native submission | PASS |
| Remote numerical correctness and physical execution | PASS |
| Notebook binding and completed-job cross-client recovery | PASS |
| Unique submission and resource release | PASS |
| Independent Terminal and asynchronous survival after client exit | NOT VERIFIED |

**GFLOW RESEARCH WORKFLOW — LOCAL & REMOTE GPU — PASS, SUPERVISED USE** under the revised scope. Original P1 supported. Original P2 partly supported and the original asynchronous hypothesis remains inconclusive. Desktop stayed active throughout the job. No claim of unattended research, complete MCP integration, power-loss persistence or unified multi-host scheduling. Independent human review remains pending.

## Independent Technical Supervisor Final Acceptance

On 2026-12-15 the Independent Technical Supervisor approved technical closeout of the revised scope at `4c8dd9a72c6d610783c144d303c730b25830e3b2`.

**GFLOW RESEARCH WORKFLOW — LOCAL & REMOTE GPU — PASS, SUPERVISED USE**

Research projects may use GFlow on authorized resources under human supervision. The review covered the GitHub source, experiment reports, full commit diff and experimental design logic. The supervisor did not independently reproduce the hardware runs.

### Accepted capabilities and evidence

The accepted workflow covers agent resource discovery, native Desktop Codex submission, local and remote GFlow scheduling, physical GPU execution evidence, numerical correctness for the synthetic tests, Research Notebook binding, completed-job recovery across Codex and Claude Code, duplicate submission prevention and GPU release. Both original Notebook validator modes passed with zero warnings.

| Experiment | Reviewed outcome |
|---|---|
| ACC-E1, local Job 8 | **NO-GO retained.** The maximum absolute error exceeded the registered bound and a contemporaneous host observation was missing. Later runs do not change that decision. |
| ACC-E2, local RTX 3060, Job 9 | All 256 comparisons had zero absolute and relative error. 23 matching GPU samples. Claude Code recovered the completed job. |
| ACC-E3, PSU RTX PRO 6000 Blackwell GPU 2, Job 17 | All 65,536 comparisons had zero absolute and relative error. 26 matching GPU samples. Allocation lasted 48.298 seconds. Claude Code recovered the completed remote job. One submission, no automatic retries, GPU released. |

For ACC-E3, Claude Code queried the remote scheduler and reviewed the artifacts. It relied in part on evidence retrieved by Desktop Codex and on the Desktop reviewer's independent matrix recomputation. Claude did not independently perform every check.

### Operational boundaries

GFlow provides independent compute infrastructure. The local and remote schedulers remain separate. Claude Code and Codex discover authorized resources through Research Resources and use the GFlow CLI, connecting over SSH for remote work. The Research Notebook records experiments, host and scheduler identity, job IDs, evidence, results and scientific judgments.

Mojito Research manages and visualizes research knowledge. GPU scheduling stays with GFlow. Orca is optional for agent session and worktree management. This workflow requires no direct Mojito–GFlow API integration, MCP, additional GPU dashboard or agent controller.

### Limits retained at closeout

- **NOT VERIFIED** — independent Terminal Codex submission and live continuation after Agent A exits. The original ACC-E3 P2 client-exit condition remains unverified. Completed-job recovery establishes no ordering across client exit.
- **OUT OF SCOPE** — unattended research, complete MCP integration, reboot or power-loss persistence and unified multi-host scheduling.

These limits do not block supervised use. The accepted production release remains `v0.4.19-research.2` at `1e4d262da3dd0b79f4a8bd97a71dff2a4d83ccb9`. No redeployment or scheduler restart is needed.
