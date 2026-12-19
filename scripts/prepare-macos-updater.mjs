import { mkdirSync, existsSync, readFileSync, writeFileSync, rmSync, mkdtempSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
if (process.platform !== 'darwin') process.exit(0);
const root = fileURLToPath(new URL('../', import.meta.url));
const destination = join(root,'vendor/sparkle');
const digest = '1a856d2a9edb8e628de88121d7be04cf0e2167f8641650b78fca00b14244cf27';
const marker = join(destination,'.verified-2.10.1');
if (existsSync(marker) && readFileSync(marker,'utf8').trim() === digest && existsSync(join(destination,'Sparkle.framework'))) process.exit(0);
const temporary = mkdtempSync(join(tmpdir(),'brix-sparkle-'));
function run(command,args) { const r=spawnSync(command,args,{stdio:'inherit'}); if(r.status!==0)throw new Error(`${command} failed`); }
try {
  const archive=join(temporary,'Sparkle.tar.xz');
  run('curl',['--proto','=https','--proto-redir','=https','--fail','--location','--silent','--show-error','https://github.com/sparkle-project/Sparkle/releases/download/2.10.1/Sparkle-2.10.1.tar.xz','--output',archive]);
  if(createHash('sha256').update(readFileSync(archive)).digest('hex')!==digest)throw new Error('Sparkle distribution checksum mismatch');
  mkdirSync(destination,{recursive:true});
  run('tar',['-xf',archive,'-C',destination,'Sparkle.framework','bin','LICENSE']);
  writeFileSync(marker,`${digest}\n`);
} finally { rmSync(temporary,{recursive:true,force:true}); }
