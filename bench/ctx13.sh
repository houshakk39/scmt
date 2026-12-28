#!/bin/bash
# Round 13: card memory by context size; the server must start with all layers on the card and answer one short request
cd ~/llm-ab; M=models/Qwen3.5-2B-Q4_K_M.gguf; D=models/Qwen3.5-0.8B-Q4_K_M.gguf; TQ="-ctk q8_0 -ctv turbo3"
for s in "plain|-ctk f16 -ctv f16" "solo|$TQ" "spec|$TQ -md $D -ngld 99 --spec-type draft-simple"; do for c in 65536 131072 196608 262144; do
  src/build/bin/llama-server -m $M -ngl 99 -np 1 --host 127.0.0.1 --port 8080 -c $c ${s#*|} > ctx.log 2>&1 & p=$!
  ok=no; for i in $(seq 90); do curl -sf 127.0.0.1:8080/health >/dev/null && { ok=yes; break; }; kill -0 $p 2>/dev/null || break; sleep 1; done
  [ $ok = yes ] && { curl -sf -m 120 127.0.0.1:8080/v1/chat/completions -H 'Content-Type: application/json' -d '{"messages":[{"role":"user","content":"Say hi."}],"max_tokens":40}' >/dev/null || ok=no; }
  echo "${s%%|*} context $c: starts and answers $ok, card $(nvidia-smi --query-gpu=memory.used --format=csv,noheader)"; kill $p 2>/dev/null; wait $p 2>/dev/null; sleep 4
  [ $ok = no ] && break; done; done
for c in 4096 8192 32768; do curl -s 127.0.0.1:11434/api/chat -d "{\"model\":\"qwen3.5:2b\",\"stream\":false,\"messages\":[{\"role\":\"user\",\"content\":\"Say hi.\"}],\"options\":{\"num_ctx\":$c,\"num_predict\":40}}" >/dev/null; echo "ollama context $c: $(ollama ps | tail -1 | tr -s ' ')"; curl -s 127.0.0.1:11434/api/generate -d '{"model":"qwen3.5:2b","keep_alive":0}' >/dev/null; sleep 5; done
