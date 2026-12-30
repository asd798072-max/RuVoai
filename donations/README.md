# RuForma donations

Deploy worker.js as a classic Cloudflare Worker. Configure the KiPay signing secret as KIPAY_WEBHOOK_SECRET in the Worker’s secrets. Check GET /health and send a test event to POST /webhooks/kipay. Run node donations/test.cjs to test with simulated transactions.

Only ruforma-studio-donate messages are verified against KiPay. This receiver does not store payments or give rewards. The APK checks payment status separately.
