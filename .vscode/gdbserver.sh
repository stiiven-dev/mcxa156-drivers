#!/usr/bin/env bash
echo "starting gdbserver"
/usr/local/LinkServer_26.12.162/LinkServer gdbserver MCXA156:FRDM-MCXA156 &
pid=$!

# wait until port 3333 is listening
until ss -ltn | grep -q ':3333 '; do
  kill -0 $pid 2>/dev/null || exit 1
  sleep 0.2
done

echo "gdbserver ready"
wait $pid