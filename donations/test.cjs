// Run with Node 22 or newer
const source = require('node:fs').readFileSync(__dirname+'/worker.js','utf8');
const context = {URL,Request,Response,TextEncoder,TextDecoder,AbortSignal,crypto:require('node:crypto').webcrypto,
  addEventListener(){},fetch:async()=>{calls++;return Response.json(t)}};
require('node:vm').runInNewContext(source,context);
const {webhook}=context;
const assert=require('node:assert/strict');
const crypto=require('node:crypto');

const secret='testing';
let calls=0;
const t={trx_id:'SBX-TEST',status:'paid',note:'ruforma-studio-donate-0000111122223333',amount:10200,requested_amount:10000,mode:'sandbox'};

async function test(body,expected,age=0,invalid=false,configured=true){
 const ts=new Date(Date.now()-age).toISOString(),id='delivery-1',raw=JSON.stringify(body);
 const sig=crypto.createHmac('sha256',secret).update(ts+'.'+id+'.'+raw).digest('hex');
 const r=await webhook(new Request('https://example.com/webhooks/kipay',{method:'POST',headers:{'X-Webhook-Timestamp':ts,'X-Webhook-Event':body.event,'X-Webhook-Delivery':id,'X-Webhook-Signature':'sha256='+sig},body:raw+(invalid?' ':'')}),configured?secret:'');
 assert.equal(r.status,expected);
}
(async()=>{
 const paid={event:'transaction.paid',transaction:t};
 await test({event:'webhook.test'},204);
 await test(paid,503,0,false,false);
 await test(paid,401,0,true);
 await test(paid,401,360000);
 await test({...paid,transaction:{...t,note:'forma-donate'}},204);
 assert.equal(calls,0);
 await test(paid,204);await test(paid,204);
 await test({...paid,transaction:{...t,amount:11200}},409);
 assert.equal(calls,3);console.log('8 checks passed');
})();
