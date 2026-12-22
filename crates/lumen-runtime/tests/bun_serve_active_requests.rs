use lumen_runtime::Runtime;

#[test]
fn bun_serve_reports_active_requests_and_their_peers() {
    Runtime::new()
        .eval_module(
            r#"
            const settled = () => new Promise((done) => setTimeout(done, 10));
            async function until(check, label) {
                for (let i = 0; i < 200; i++) {
                    if (check()) return;
                    await settled();
                }
                throw Error(`timed out: ${label}`);
            }

            let release;
            const gate = new Promise((done) => { release = done; });
            let last;
            const server = Bun.serve({
                hostname: "127.0.0.1",
                port: 0,
                error: () => new Response("failed", { status: 500 }),
                async fetch(request, server) {
                    last = request;
                    const { pathname } = new URL(request.url);
                    if (pathname === "/throw") throw Error("handler failed");
                    if (pathname === "/wait") await gate;
                    return Response.json({ pending: server.pendingRequests, peer: server.requestIP(request) });
                },
            });
            try {
                if (server.pendingRequests !== 0) throw Error("pending before any request");

                const { pending, peer } = await (await fetch(server.url)).json();
                if (pending !== 1) throw Error(`pending in handler: ${pending}`);
                if (peer?.address !== "127.0.0.1" || peer.family !== "IPv4" || !(peer.port > 0)) {
                    throw Error(`peer: ${JSON.stringify(peer)}`);
                }
                await until(() => server.pendingRequests === 0, "first request");
                if (server.requestIP(last) !== null) throw Error("finished request has a peer");
                if (server.requestIP(new Request(server.url)) !== null) throw Error("foreign request has a peer");

                const waiting = [fetch(new URL("/wait", server.url)), fetch(new URL("/wait", server.url))];
                await until(() => server.pendingRequests === 2, "two waiting requests");
                release();
                await Promise.all(waiting);
                await until(() => server.pendingRequests === 0, "waiting requests");

                const failed = await fetch(new URL("/throw", server.url));
                if (failed.status !== 500) throw Error(`status ${failed.status}`);
                await until(() => server.pendingRequests === 0, "failed request");
            } finally {
                release();
                await server.stop(true);
            }
            "#,
            "bun_serve_active_requests.mjs",
        )
        .unwrap();
}
