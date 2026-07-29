NOW_MS=$(python3 -c 'import time; print(time.time_ns() // 1_000_000)')
START_MS=$((NOW_MS - 86400000))
echo $START_MS

curl --fail-with-body --silent --show-error \
--get 'http://127.0.0.1:8080/api/status' \
--data-urlencode 'hc_id=1' \
--data-urlencode 'device_id=1' \
--data-urlencode "start_time=$START_MS" \
--data-urlencode "end_time=$NOW_MS" \