import test from 'node:test';
import assert from 'node:assert/strict';
import { filterHistory } from '../src/history-ui.js';
test('history search returns newest first without modifying persisted order',()=>{
  const records=[{url:'https://example.com/1',title:'Üretim'},{url:'https://example.com/2',title:'GEÇMİŞ'}];
  assert.equal(filterHistory(records,'geçmiş')[0].url,records[1].url);
  assert.deepEqual(filterHistory(records,''),[records[1],records[0]]);assert.equal(records[0].title,'Üretim');
});
