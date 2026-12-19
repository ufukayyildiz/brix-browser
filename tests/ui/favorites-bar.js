import '../../src/style.css';
import { attachFavoritesBar } from '../../src/favorites-bar.js';
import { translate } from '../../src/i18n.js';
const $=id=>document.getElementById(id);
const module=attachFavoritesBar({bar:$('favorites-bar'),items:$('favorites-bar-items'),empty:$('favorites-bar-empty'),more:$('favorites-bar-more'),menu:$('favorites-overflow-menu'),list:$('favorites-overflow-list'),backdrop:$('favorites-overflow-backdrop'),all:$('favorites-overflow-all'),text:(key,vars)=>translate('tr',key,vars),onError:console.error,onMenuChange:async open=>{$('fixture-page').style.visibility=open?'hidden':'visible';return true;},onOpen:async(url,newTab)=>{$('opened').textContent=(newTab?'Yeni sekme: ':'Açıldı: ')+url;},onAll:()=>{$('opened').textContent='Tüm kayıtlar';return module.close();}});
function render(){const visible=$('show-bar').checked;document.body.dataset.favoritesBar=String(visible);module.update(Array.from({length:Math.max(0,Math.min(500,Number($('count').value)))},(_,i)=>({title:`${i+1}. Örnek sık kullanılan sayfa`,url:`https://example.com/page-${i+1}`})),visible);}
$('show-bar').onchange=render;$('count').oninput=render;render();
