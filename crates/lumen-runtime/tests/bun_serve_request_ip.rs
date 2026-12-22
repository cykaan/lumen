use lumen_runtime::Runtime;

#[test]
fn bun_serve_request_ip_describes_the_peer_of_an_active_request() {
    Runtime::new()
        .eval_module(
            r#"
            async function finished(server, request) {
                for (let i = 0; i < 200; i++) {
                    if (server.requestIP(request) === null) return;
                    await new Promise((done) => setTimeout(done, 10));
                }
                throw Error(`finished request still has a peer: ${request.url}`);
            }
            const requests = new Map();
            const server = Bun.serve({
                hostname: "127.0.0.1",
                port: 0,
                error: () => new Response("failed", { status: 500 }),
                async fetch(request, server) {
                    const { pathname } = new URL(request.url);
                    requests.set(pathname, request);
                    if (pathname === "/throw") throw Error("handler failed");
                    const before = server.requestIP(request);
                    await new Promise((done) => setTimeout(done, 5));
                    return Response.json([before, server.requestIP(request), server.requestIP(request.clone())]);
                },
            });
            try {
                const [before, after, clone] = await (await fetch(new URL("/ok", server.url))).json();
                if (before?.address !== "127.0.0.1" || before.family !== "IPv4" || !(before.port > 0)) {
                    throw Error(`peer: ${JSON.stringify(before)}`);
                }
                if (JSON.stringify(after) !== JSON.stringify(before)) throw Error("peer lost after an await");
                if (clone !== null) throw Error("a clone has no connection");
                await finished(server, requests.get("/ok"));

                const failed = await fetch(new URL("/throw", server.url));
                if (failed.status !== 500) throw Error(`status ${failed.status}`);
                await finished(server, requests.get("/throw"));

                if (server.requestIP(new Request(server.url)) !== null) throw Error("foreign request has a peer");
            } finally {
                await server.stop(true);
            }
            "#,
            "bun_serve_request_ip.mjs",
        )
        .unwrap();
}
