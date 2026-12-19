import { spawnSync } from 'node:child_process';
import { readFileSync, existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
const root=fileURLToPath(new URL('../',import.meta.url));
const args=process.argv.slice(2);if(args[0]==='build')args.shift();
const appStore=process.env.BRIX_DISTRIBUTION==='appstore';
function run(command,argv,env=process.env){const r=spawnSync(command,argv,{cwd:root,stdio:'inherit',env});if(r.status!==0)process.exit(r.status||1);}
const buildEnv = { ...process.env };
if (process.platform === 'darwin' && !appStore) {
  // Only notarize the final bundle, after the Sparkle components are re-signed.
  for (const key of ['APPLE_ID','APPLE_PASSWORD','APPLE_API_KEY','APPLE_API_ISSUER','APPLE_API_KEY_PATH']) delete buildEnv[key];
}
run(process.execPath,[join(root,'node_modules/@tauri-apps/cli/tauri.js'),'build',...args],buildEnv);
if(process.platform==='darwin'){
 const targetIndex=args.indexOf('--target'),configIndex=args.indexOf('--config');
 let name='Brix Browser';if(configIndex>=0)name=JSON.parse(readFileSync(args[configIndex+1],'utf8')).productName||name;
 const app=join(root,'src-tauri/target',targetIndex>=0?args[targetIndex+1]:'',args.includes('--debug')?'debug':'release','bundle/macos',`${name}.app`);
 if(existsSync(app)&&!appStore){
  run('sh',[join(root,'scripts/finalize-macos-app.sh'),app]);
  // Re-signing nested services changes the notarization seal; submit the final
  // bundle when distribution credentials are supplied, never an earlier copy.
  if(process.env.BRIX_NOTARY_PROFILE || (process.env.APPLE_ID && process.env.APPLE_PASSWORD && process.env.APPLE_TEAM_ID)){
   run('sh',[join(root,'scripts/notarize-macos.sh'),app]);
  }
 }
}
