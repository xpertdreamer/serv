#!/usr/bin/env bash

cd "$(dirname "$0")"

# ./build/server >/dev/null 2>&1 &
mkdir -p logs/

./build/server >> logs/server.log 2>&1 &
SERVER_PID=$!
trap 'kill "$SERVER_PID" 2>/dev/null' EXIT

sleep 1
# ./build/client 127.0.0.1 4321
cd client/
source .venv/bin/activate
python3 client.py
