#!/usr/bin/env node
/**
 * install-agents.mjs
 *
 * Copia os agentes de papel de `.opencode/agent/` para um projeto consumidor.
 *
 * Uso:
 *   node scripts/install-agents.mjs --target=../meu-projeto
 *   node scripts/install-agents.mjs --target=../meu-projeto --force
 *
 * Sem dependências externas.
 */
import { copyFileSync, existsSync, mkdirSync, readdirSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const args = Object.fromEntries(
  process.argv
    .slice(2)
    .filter((arg) => arg.startsWith('--'))
    .map((arg) => {
      const [key, value] = arg.slice(2).split('=');
      return [key, value ?? 'true'];
    }),
);

if (!args.target) {
  console.error('Uso: node scripts/install-agents.mjs --target=<project-path> [--force]');
  process.exit(1);
}

const here = dirname(fileURLToPath(import.meta.url));
const source = resolve(here, '..', '.opencode', 'agent');
const targetRoot = resolve(args.target);
const destination = join(targetRoot, '.opencode', 'agent');
const force = args.force === 'true';

if (!existsSync(source)) {
  console.error(`Diretório de agentes não encontrado: ${source}`);
  process.exit(1);
}

if (!existsSync(targetRoot)) {
  console.error(`Projeto alvo não encontrado: ${targetRoot}`);
  process.exit(1);
}

mkdirSync(destination, { recursive: true });

let copied = 0;
let skipped = 0;

for (const name of readdirSync(source).filter((file) => file.endsWith('.md')).sort()) {
  const from = join(source, name);
  const to = join(destination, name);

  if (existsSync(to) && !force) {
    console.log(`  [skip]   ${relative(targetRoot, to)} (use --force para sobrescrever)`);
    skipped += 1;
    continue;
  }

  copyFileSync(from, to);
  console.log(`  [copied] ${relative(targetRoot, to)}`);
  copied += 1;
}

console.log(`\nAgents: ${copied} copiado(s), ${skipped} ignorado(s).`);
console.log('Reinicie o opencode para carregar os agentes.');
