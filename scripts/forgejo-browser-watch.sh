#!/usr/bin/env bash
# Stop only the inferior PID recorded by this job's debugger, then retain OS state.
set -euo pipefail
pid_file=release-evidence/browser-debuggee.pid
for attempt in $(seq 1 60); do
  [[ -s "$pid_file" ]] && break
  sleep 1
done
pid=$(cat "$pid_file")
[[ "$pid" =~ ^[0-9]+$ ]] && (( pid > 1 ))
sleep 45
[[ "$(readlink /proc/"$pid"/exe)" == "$1" ]] || exit 0
{
  date -u
  for task in /proc/"$pid"/task/*; do
    echo "Thread: $task"
    grep -E '^(Name|State|Pid|Tgid|PPid|VmRSS|Threads|voluntary_ctxt_switches|nonvoluntary_ctxt_switches):' "$task/status" || true
    cat "$task/wchan" "$task/stack" || true
  done
  echo "Stopping debuggee PID $pid for stack capture"
  kill -STOP "$pid"
} > release-evidence/browser-os-state.log 2>&1