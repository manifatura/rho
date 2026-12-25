"""A stand-in for llama-server that plays one scripted session to rho.

Serves /v1/models, /props and streamed /v1/chat/completions: one reply from script.json per
request that offers tools, and a title for one that doesn't. Logs each request body to
requests.jsonl in the folder given. Usage: server.py <port> <folder>
"""
import json, sys, time, pathlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HERE = pathlib.Path(__file__).parent
MODEL = "local-model"
REPLIES = json.loads((HERE / "script.json").read_text())
state = {"n": 0}

class H(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def send(self, kind, body):
        b = body.encode()
        self.send_response(200); self.send_header("content-type", kind)
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        if self.path.endswith("/models"):
            self.send("application/json", json.dumps({"object": "list", "data": [{"id": MODEL, "object": "model"}]}))
        elif self.path == "/props":
            self.send("application/json", json.dumps({"default_generation_settings": {"n_ctx": 131072}}))
        else:
            self.send_response(404); self.end_headers()
    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers.get("content-length", 0))) or b"null")
        with open(pathlib.Path(sys.argv[2]) / "requests.jsonl", "a") as f: f.write(json.dumps(body) + "\n")
        if not self.path.endswith("/chat/completions"):
            self.send_response(404); self.end_headers(); return
        msgs = body.get("messages", [])
        # A title request has no tools: answer it with a title.
        if not body.get("tools"):
            reply = {"deltas": [{"content": "Fix the hours in parse_duration"}], "finish": "stop"}
        else:
            reply = REPLIES[min(state["n"], len(REPLIES) - 1)]; state["n"] += 1
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for d in reply["deltas"]:
            for piece in split(d):
                chunk = {"choices": [{"index": 0, "delta": piece}]}
                self.wfile.write(f"data: {json.dumps(chunk)}\n\n".encode()); self.wfile.flush()
                time.sleep(0.06)
        usage = {"prompt_tokens": 4200 + 900 * state["n"], "completion_tokens": 45}
        end = {"choices": [{"index": 0, "delta": {}, "finish_reason": reply["finish"]}], "usage": usage}
        self.wfile.write(f"data: {json.dumps(end)}\n\ndata: [DONE]\n\n".encode())

def split(delta):
    """Streams text a few words at a time, so it types out as a model's would."""
    text = delta.get("content")
    if not text: return [delta]
    words = text.split(" ")
    return [{"content": " ".join(words[i:i+3]) + (" " if i + 3 < len(words) else "")} for i in range(0, len(words), 3)]

ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), H).serve_forever()
