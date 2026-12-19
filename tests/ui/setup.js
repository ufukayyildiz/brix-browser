import '../../src/style.css';
import { attachSetup } from '../../src/setup.js';
import { translate } from '../../src/i18n.js';
let language='tr';
const setup=attachSetup({root:document.getElementById('onboarding'),text:key=>translate(language,key),onLanguage:next=>{language=next;document.documentElement.lang=next;},onError:console.error,onComplete:async request=>{document.getElementById('result').textContent='SAMPLE SAVED: '+JSON.stringify(request);}});
void setup.open(language);
