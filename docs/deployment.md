# Deploy to Nginx and Cloudflare

Build on Linux or copy a verified static build. Confirm domain ownership using the .np registrar account and verify DNS control before publishing. The public registrar returned taken for the proposed domain, and DNS did not resolve during verification. Set `SITE_ORIGIN` to the final HTTPS origin when building.

```sh
SITE_ORIGIN=https://sajenmaharjan.com.np cargo run --release --locked -- build
cargo run --locked -- check-links
```

Copy the complete `dist/` output into a fresh directory such as `/srv/sajen-archive/releases/<revision>`. Verify ownership and permissions for the Nginx worker. Point the archive-specific `/srv/sajen-archive/current` symlink at the release. Keep the previous release intact. Use a temporary symlink and rename it over `current` on the same filesystem to switch atomically. Repoint it to the previous release to roll back.

Review [deploy/nginx.conf](../deploy/nginx.conf) as a new vhost and adapt the certificate paths. Run `nginx -t` before reloading. Obtain a certificate using the provider's verification workflow, and set Cloudflare to Full (strict). HSTS is appropriate after HTTPS is stable. Configure CDN cache policies to respect origin page and asset lifetimes and purge the archive's URLs after rollback if required.

Verify /, an article, /sitemap.xml, /feed.xml and /wasm/fourier.wasm over HTTPS. Check `application/wasm`, Content-Security-Policy, the correct canonical origin, the 404 status code and content compression. Nginx gzip is included. Enable Brotli at Cloudflare or through a tested installed Nginx module if desired. There is no application port or systemd service in production.

## Search launch

After the verified HTTPS origin is live, add the domain in [Google Search Console](https://search.google.com/search-console/about) and verify it using the DNS record Search Console provides. Submit `/sitemap.xml` and inspect the homepage, About page and one publication using URL Inspection. Confirm each can be fetched and has the expected canonical URL. Use the public site URL on your LinkedIn and GitHub profiles so people can follow it back to the archive.
