// RuForma Studio only. Set KIPAY_WEBHOOK_SECRET in Cloudflare, never in the APK.
const endpoint = 'https://api.kipay.biz.id/api/pay/qpg_pub_FEyxlND6S9qE_OUKuUDnWAzjoNwi0cfI/transactions/';
const note = /^ruforma-studio-donate-[0-9a-f]{16}$/;
const enc = new TextEncoder();
async function webhook(req, secret) {
  const url = new URL(req.url);
  if (url.pathname === '/health' && req.method === 'GET') {
    return Response.json({service:'ruforma-donations',configured:!!secret});
  }
  const reply = status => new Response(null,{status});
  if (url.pathname !== '/webhooks/kipay') return reply(404);
  if (req.method !== 'POST') return reply(405);
  if (!secret) return reply(503);
  const ts = req.headers.get('X-Webhook-Timestamp') || '';
  const id = req.headers.get('X-Webhook-Delivery');
  const sig = req.headers.get('X-Webhook-Signature') || '';
  if (!id || id.length>256 || !/^sha256=[0-9a-f]{64}$/i.test(sig) ||
      !Number.isFinite(Date.parse(ts)) || Math.abs(Date.now()-Date.parse(ts))>300000) return reply(401);
  if (!req.body || Number(req.headers.get('content-length'))>65536) return reply(413);
  const reader=req.body.getReader(), prefix=enc.encode(ts+'.'+id+'.');
  const bytes=new Uint8Array(prefix.length+65536);
  bytes.set(prefix);
  let end=prefix.length;
  for(;;){
    const {done,value}=await reader.read();
    if(done)break;
    if(end+value.length>bytes.length){await reader.cancel();return reply(413);}
    bytes.set(value,end);end+=value.length;
  }
  const key=await crypto.subtle.importKey('raw',enc.encode(secret),{name:'HMAC',hash:'SHA-256'},false,['verify']);
  const signature=Uint8Array.from(sig.slice(7).match(/../g),x=>parseInt(x,16));
  if(!await crypto.subtle.verify('HMAC',key,signature,bytes.subarray(0,end)))return reply(401);
  let event;
  try{event=JSON.parse(new TextDecoder().decode(bytes.subarray(prefix.length,end)));}
  catch{return reply(400);}
  if(event?.event!==req.headers.get('X-Webhook-Event'))return reply(400);
  if(event.event==='webhook.test')return reply(204);
  const t=event.transaction;
  if(!note.test(t?.note))return reply(204);
  if(event.event!=='transaction.paid')return reply(204);
  if(!/^[a-zA-Z0-9_-]{1,96}$/.test(t.trx_id||'')||t.status!=='paid'||!Number.isSafeInteger(t.amount)||t.amount<=0)return reply(400);
  // Verification is read-only and repeatable. The app checks status independently.
  const res=await fetch(endpoint+t.trx_id,{redirect:'error',signal:AbortSignal.timeout(6000)});
  if(!res.ok)return reply(502);
  const verified=await res.json();
  if(verified.status!=='paid'||!['trx_id','mode','amount','requested_amount','note'].every(k=>verified[k]===t[k]))return reply(409);
  return reply(204);
}
addEventListener('fetch',event=>event.respondWith(webhook(event.request,typeof KIPAY_WEBHOOK_SECRET==='string'?KIPAY_WEBHOOK_SECRET:'').catch(()=>new Response(null,{status:502}))));
