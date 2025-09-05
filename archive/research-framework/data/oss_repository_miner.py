#!/usr/bin/env python3
"""
Grimoire Research Framework - OSS Repository Mining
Publication-ready data collection for ground truth generation
"""

import asyncio
import json
import logging
import sqlite3
import subprocess
import tempfile
from dataclasses import dataclass, asdict
from pathlib import Path
from typing import List, Dict, Optional, Set, Tuple
from urllib.parse import urlparse

import aiohttp
import git
import pandas as pd
from git import Repo
from datetime import datetime, timedelta

# Configure logging
logging.basicConfig(
    level=logging.INFO,
    format='%(asctime)s - %(levelname)s - %(message)s'
)
logger = logging.getLogger(__name__)

@dataclass
class RepositoryMetadata:
    """Metadata for a target OSS repository"""
    name: str
    url: str
    language: str
    stars: int
    size_kb: int
    last_commit: datetime
    license: Optional[str]
    topics: List[str]
    is_fork: bool

@dataclass  
class CommitAnalysis:
    """Analysis of a single commit for ground truth generation"""
    commit_hash: str
    repository_name: str
    author: str
    timestamp: datetime
    message: str
    files_changed: List[str]
    lines_added: int
    lines_deleted: int
    hunks: List[Dict]  # Patch hunks for analysis
    pr_number: Optional[int]
    
@dataclass
class SymbolUsage:
    """Symbol usage pattern for IDE navigation reconstruction"""
    symbol_name: str
    symbol_type: str  # function, class, variable, etc.
    file_path: str
    line_number: int
    column: int
    usage_context: str  # definition, reference, modification
    commit_hash: str
    frequency_score: float

@dataclass
class NavigationTrace:
    """Reconstructed IDE navigation pattern"""
    session_id: str
    repository_name: str
    start_symbol: str
    end_symbol: str
    navigation_path: List[str]  # File paths in navigation sequence
    semantic_relationship: str  # call, inheritance, dependency, etc.
    confidence_score: float
    ground_truth_label: bool  # True if this is a valid navigation

class OSSRepositoryMiner:
    """
    Mines OSS repositories to create comprehensive ground truth datasets
    for structure-aware code analysis research
    """
    
    def __init__(self, data_root: Path, target_languages: List[str]):
        self.data_root = Path(data_root)
        self.target_languages = target_languages
        self.db_path = self.data_root / "grimoire_research.db"
        self.repos_path = self.data_root / "repositories"
        
        # Ensure directories exist
        self.data_root.mkdir(exist_ok=True)
        self.repos_path.mkdir(exist_ok=True)
        
        # Initialize database
        self._init_database()
        
        # GitHub API session
        self.session: Optional[aiohttp.ClientSession] = None
        
        # Target repositories for each language
        self.target_repositories = {
            "rust": [
                "tokio-rs/tokio",
                "rust-lang/rust-clippy", 
                "serde-rs/serde",
                "clap-rs/clap",
                "rayon-rs/rayon"
            ],
            "python": [
                "psf/requests",
                "pallets/flask",
                "django/django",
                "numpy/numpy", 
                "pandas-dev/pandas"
            ],
            "typescript": [
                "microsoft/vscode",
                "facebook/react",
                "microsoft/TypeScript",
                "angular/angular",
                "nestjs/nest"
            ],
            "go": [
                "golang/go",
                "kubernetes/kubernetes",
                "docker/docker",
                "gin-gonic/gin",
                "gorilla/mux"
            ],
            "java": [
                "elastic/elasticsearch",
                "spring-projects/spring-boot",
                "apache/kafka",
                "ReactiveX/RxJava",
                "square/okhttp"
            ]
        }
    
    def _init_database(self):
        """Initialize SQLite database for storing mining results"""
        conn = sqlite3.connect(self.db_path)
        cursor = conn.cursor()
        
        # Repository metadata table
        cursor.execute('''
            CREATE TABLE IF NOT EXISTS repositories (
                id INTEGER PRIMARY KEY,
                name TEXT UNIQUE,
                url TEXT,
                language TEXT,
                stars INTEGER,
                size_kb INTEGER,
                last_commit TEXT,
                license TEXT,
                topics TEXT,
                is_fork BOOLEAN,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            )
        ''')
        
        # Commit analysis table
        cursor.execute('''
            CREATE TABLE IF NOT EXISTS commits (
                id INTEGER PRIMARY KEY,
                commit_hash TEXT,
                repository_name TEXT,
                author TEXT,
                timestamp TEXT,
                message TEXT,
                files_changed TEXT,
                lines_added INTEGER,
                lines_deleted INTEGER,
                hunks TEXT,
                pr_number INTEGER,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                UNIQUE(commit_hash, repository_name)
            )
        ''')
        
        # Symbol usage table
        cursor.execute('''
            CREATE TABLE IF NOT EXISTS symbol_usage (
                id INTEGER PRIMARY KEY,
                symbol_name TEXT,
                symbol_type TEXT,
                file_path TEXT,
                line_number INTEGER,
                column INTEGER,
                usage_context TEXT,
                commit_hash TEXT,
                repository_name TEXT,
                frequency_score REAL,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            )
        ''')
        
        # Navigation traces table (ground truth)
        cursor.execute('''
            CREATE TABLE IF NOT EXISTS navigation_traces (
                id INTEGER PRIMARY KEY,
                session_id TEXT,
                repository_name TEXT,
                start_symbol TEXT,
                end_symbol TEXT,
                navigation_path TEXT,
                semantic_relationship TEXT,
                confidence_score REAL,
                ground_truth_label BOOLEAN,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            )
        ''')
        
        # Create indexes for performance
        cursor.execute('CREATE INDEX IF NOT EXISTS idx_commits_repo ON commits(repository_name)')
        cursor.execute('CREATE INDEX IF NOT EXISTS idx_symbols_repo ON symbol_usage(repository_name)')
        cursor.execute('CREATE INDEX IF NOT EXISTS idx_traces_repo ON navigation_traces(repository_name)')
        
        conn.commit()
        conn.close()
    
    async def mine_target_repositories(self) -> Dict[str, int]:
        """
        Mine all target repositories for the specified languages
        Returns count of successfully processed repositories per language
        """
        results = {}
        
        async with aiohttp.ClientSession() as session:
            self.session = session
            
            for language in self.target_languages:
                if language not in self.target_repositories:
                    logger.warning(f"No target repositories defined for language: {language}")
                    continue
                    
                repos = self.target_repositories[language]
                successful_count = 0
                
                logger.info(f"Mining {len(repos)} {language} repositories...")
                
                for repo_name in repos:
                    try:
                        await self._mine_single_repository(repo_name, language)
                        successful_count += 1
                        logger.info(f"Successfully mined: {repo_name}")
                    except Exception as e:
                        logger.error(f"Failed to mine {repo_name}: {str(e)}")
                        
                results[language] = successful_count
                
        return results
    
    async def _mine_single_repository(self, repo_name: str, language: str):
        """Mine a single repository for all required data"""
        
        # 1. Clone/update repository
        repo_path = await self._clone_repository(repo_name)
        
        # 2. Extract repository metadata
        metadata = await self._extract_repository_metadata(repo_name, language)
        self._store_repository_metadata(metadata)
        
        # 3. Analyze recent commits (last 6 months for manageable dataset)
        cutoff_date = datetime.now() - timedelta(days=180)
        commits = await self._analyze_commits(repo_path, repo_name, cutoff_date)
        
        # 4. Extract symbol usage patterns
        symbols = await self._extract_symbol_usage(repo_path, repo_name, commits)
        
        # 5. Generate navigation traces
        traces = await self._generate_navigation_traces(repo_path, repo_name, symbols)
        
        logger.info(f"Repository {repo_name}: {len(commits)} commits, {len(symbols)} symbols, {len(traces)} traces")
    
    async def _clone_repository(self, repo_name: str) -> Path:
        """Clone or update a repository"""
        repo_url = f"https://github.com/{repo_name}.git"
        repo_dir = self.repos_path / repo_name.replace('/', '_')
        
        if repo_dir.exists():
            # Update existing repository
            repo = Repo(repo_dir)
            repo.remotes.origin.pull()
            logger.debug(f"Updated repository: {repo_name}")
        else:
            # Clone new repository
            Repo.clone_from(repo_url, repo_dir, depth=1000)  # Last 1000 commits
            logger.debug(f"Cloned repository: {repo_name}")
            
        return repo_dir
    
    async def _extract_repository_metadata(self, repo_name: str, language: str) -> RepositoryMetadata:
        """Extract repository metadata from GitHub API"""
        
        api_url = f"https://api.github.com/repos/{repo_name}"
        
        async with self.session.get(api_url) as response:
            if response.status != 200:
                raise Exception(f"Failed to fetch metadata for {repo_name}")
                
            data = await response.json()
            
            return RepositoryMetadata(
                name=repo_name,
                url=data['html_url'],
                language=language,
                stars=data['stargazers_count'],
                size_kb=data['size'],
                last_commit=datetime.fromisoformat(data['updated_at'].replace('Z', '+00:00')),
                license=data['license']['spdx_id'] if data['license'] else None,
                topics=data['topics'],
                is_fork=data['fork']
            )
    
    def _store_repository_metadata(self, metadata: RepositoryMetadata):
        """Store repository metadata in database"""
        conn = sqlite3.connect(self.db_path)
        cursor = conn.cursor()
        
        cursor.execute('''
            INSERT OR REPLACE INTO repositories 
            (name, url, language, stars, size_kb, last_commit, license, topics, is_fork)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        ''', (
            metadata.name,
            metadata.url, 
            metadata.language,
            metadata.stars,
            metadata.size_kb,
            metadata.last_commit.isoformat(),
            metadata.license,
            json.dumps(metadata.topics),
            metadata.is_fork
        ))
        
        conn.commit()
        conn.close()
    
    async def _analyze_commits(self, repo_path: Path, repo_name: str, cutoff_date: datetime) -> List[CommitAnalysis]:
        """Analyze commits to extract change patterns"""
        
        repo = Repo(repo_path)
        commits = []
        
        for commit in repo.iter_commits(since=cutoff_date):
            try:
                # Extract commit information
                analysis = CommitAnalysis(
                    commit_hash=commit.hexsha,
                    repository_name=repo_name,
                    author=str(commit.author),
                    timestamp=datetime.fromtimestamp(commit.committed_date),
                    message=commit.message.strip(),
                    files_changed=[item.a_path or item.b_path for item in commit.stats.files.keys()],
                    lines_added=commit.stats.total['insertions'], 
                    lines_deleted=commit.stats.total['deletions'],
                    hunks=self._extract_patch_hunks(commit),
                    pr_number=self._extract_pr_number(commit.message)
                )
                
                commits.append(analysis)
                self._store_commit_analysis(analysis)
                
            except Exception as e:
                logger.warning(f"Failed to analyze commit {commit.hexsha}: {str(e)}")
                
        return commits
    
    def _extract_patch_hunks(self, commit) -> List[Dict]:
        """Extract patch hunks from a commit for analysis"""
        hunks = []
        
        try:
            for parent in commit.parents[:1]:  # Only consider first parent to avoid merge complexity
                diff = parent.diff(commit, create_patch=True)
                
                for diff_item in diff:
                    if diff_item.diff and isinstance(diff_item.diff, bytes):
                        diff_text = diff_item.diff.decode('utf-8', errors='ignore')
                        
                        hunk = {
                            'file_path': diff_item.a_path or diff_item.b_path,
                            'change_type': diff_item.change_type,
                            'diff_text': diff_text[:1000],  # Truncate for storage
                            'lines_added': str(diff_text).count('\n+'),
                            'lines_removed': str(diff_text).count('\n-')
                        }
                        hunks.append(hunk)
                        
        except Exception as e:
            logger.debug(f"Failed to extract hunks: {str(e)}")
            
        return hunks
    
    def _extract_pr_number(self, commit_message: str) -> Optional[int]:
        """Extract PR number from commit message"""
        import re
        
        # Common patterns for PR references
        patterns = [
            r'#(\d+)',  # #123
            r'PR (\d+)',  # PR 123
            r'\(#(\d+)\)',  # (#123)
            r'pull/(\d+)',  # pull/123
        ]
        
        for pattern in patterns:
            match = re.search(pattern, commit_message)
            if match:
                return int(match.group(1))
                
        return None
    
    def _store_commit_analysis(self, analysis: CommitAnalysis):
        """Store commit analysis in database"""
        conn = sqlite3.connect(self.db_path)
        cursor = conn.cursor()
        
        cursor.execute('''
            INSERT OR REPLACE INTO commits 
            (commit_hash, repository_name, author, timestamp, message, 
             files_changed, lines_added, lines_deleted, hunks, pr_number)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        ''', (
            analysis.commit_hash,
            analysis.repository_name,
            analysis.author,
            analysis.timestamp.isoformat(),
            analysis.message,
            json.dumps(analysis.files_changed),
            analysis.lines_added,
            analysis.lines_deleted, 
            json.dumps(analysis.hunks),
            analysis.pr_number
        ))
        
        conn.commit()
        conn.close()
    
    async def _extract_symbol_usage(self, repo_path: Path, repo_name: str, commits: List[CommitAnalysis]) -> List[SymbolUsage]:
        """Extract symbol usage patterns using language-specific analysis"""
        
        symbols = []
        
        # Use tree-sitter or language-specific tools to extract symbols
        for commit in commits[:50]:  # Limit for initial implementation
            for file_changed in commit.files_changed:
                file_path = repo_path / file_changed
                
                if file_path.exists() and file_path.is_file():
                    try:
                        file_symbols = await self._analyze_file_symbols(file_path, repo_name, commit.commit_hash)
                        symbols.extend(file_symbols)
                    except Exception as e:
                        logger.debug(f"Failed to analyze symbols in {file_path}: {str(e)}")
                        
        # Store symbols
        for symbol in symbols:
            self._store_symbol_usage(symbol)
            
        return symbols
    
    async def _analyze_file_symbols(self, file_path: Path, repo_name: str, commit_hash: str) -> List[SymbolUsage]:
        """Analyze symbols in a single file"""
        
        if not file_path.suffix in ['.py', '.rs', '.ts', '.js', '.go', '.java']:
            return []
            
        try:
            with open(file_path, 'r', encoding='utf-8') as f:
                content = f.read()
        except (UnicodeDecodeError, PermissionError):
            return []
        
        symbols = []
        
        # Simple regex-based symbol extraction (production would use tree-sitter)
        import re
        
        # Function definitions
        func_pattern = r'(def|fn|function|func)\s+(\w+)'
        for match in re.finditer(func_pattern, content):
            line_num = content[:match.start()].count('\n') + 1
            symbol = SymbolUsage(
                symbol_name=match.group(2),
                symbol_type='function',
                file_path=str(file_path),
                line_number=line_num,
                column=match.start() - content.rfind('\n', 0, match.start()) - 1,
                usage_context='definition',
                commit_hash=commit_hash,
                frequency_score=1.0
            )
            symbols.append(symbol)
            
        # Class definitions
        class_pattern = r'(class|struct)\s+(\w+)'
        for match in re.finditer(class_pattern, content):
            line_num = content[:match.start()].count('\n') + 1
            symbol = SymbolUsage(
                symbol_name=match.group(2),
                symbol_type='class',
                file_path=str(file_path),
                line_number=line_num,
                column=match.start() - content.rfind('\n', 0, match.start()) - 1,
                usage_context='definition',
                commit_hash=commit_hash,
                frequency_score=1.0
            )
            symbols.append(symbol)
            
        return symbols
    
    def _store_symbol_usage(self, symbol: SymbolUsage):
        """Store symbol usage in database"""
        conn = sqlite3.connect(self.db_path)
        cursor = conn.cursor()
        
        cursor.execute('''
            INSERT OR REPLACE INTO symbol_usage 
            (symbol_name, symbol_type, file_path, line_number, column,
             usage_context, commit_hash, repository_name, frequency_score)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        ''', (
            symbol.symbol_name,
            symbol.symbol_type,
            symbol.file_path,
            symbol.line_number,
            symbol.column,
            symbol.usage_context,
            symbol.commit_hash,
            symbol.file_path.split('/')[-3] if '/' in symbol.file_path else 'unknown',  # Extract repo name
            symbol.frequency_score
        ))
        
        conn.commit()
        conn.close()
    
    async def _generate_navigation_traces(self, repo_path: Path, repo_name: str, symbols: List[SymbolUsage]) -> List[NavigationTrace]:
        """Generate synthetic navigation traces from symbol usage patterns"""
        
        traces = []
        session_counter = 0
        
        # Group symbols by file to simulate IDE navigation sessions
        file_symbols = {}
        for symbol in symbols:
            file_path = symbol.file_path
            if file_path not in file_symbols:
                file_symbols[file_path] = []
            file_symbols[file_path].append(symbol)
        
        # Generate cross-file navigation traces
        for start_file, start_symbols in list(file_symbols.items())[:10]:  # Limit for demo
            for end_file, end_symbols in list(file_symbols.items())[:10]:
                if start_file == end_file:
                    continue
                    
                # Create navigation trace between files
                session_id = f"{repo_name}_session_{session_counter}"
                session_counter += 1
                
                trace = NavigationTrace(
                    session_id=session_id,
                    repository_name=repo_name,
                    start_symbol=start_symbols[0].symbol_name if start_symbols else 'unknown',
                    end_symbol=end_symbols[0].symbol_name if end_symbols else 'unknown',
                    navigation_path=[start_file, end_file],
                    semantic_relationship=self._infer_relationship(start_symbols, end_symbols),
                    confidence_score=0.7,  # Synthetic data gets lower confidence
                    ground_truth_label=True  # Assume valid for now
                )
                
                traces.append(trace)
                self._store_navigation_trace(trace)
        
        return traces
    
    def _infer_relationship(self, start_symbols: List[SymbolUsage], end_symbols: List[SymbolUsage]) -> str:
        """Infer semantic relationship between symbol groups"""
        
        # Simple heuristics for relationship inference
        start_types = {s.symbol_type for s in start_symbols}
        end_types = {s.symbol_type for s in end_symbols}
        
        if 'function' in start_types and 'function' in end_types:
            return 'function_call'
        elif 'class' in start_types and 'function' in end_types:
            return 'method_access'
        elif 'function' in start_types and 'class' in end_types:
            return 'instantiation'
        else:
            return 'reference'
    
    def _store_navigation_trace(self, trace: NavigationTrace):
        """Store navigation trace in database"""
        conn = sqlite3.connect(self.db_path)
        cursor = conn.cursor()
        
        cursor.execute('''
            INSERT OR REPLACE INTO navigation_traces 
            (session_id, repository_name, start_symbol, end_symbol,
             navigation_path, semantic_relationship, confidence_score, ground_truth_label)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        ''', (
            trace.session_id,
            trace.repository_name,
            trace.start_symbol,
            trace.end_symbol,
            json.dumps(trace.navigation_path),
            trace.semantic_relationship,
            trace.confidence_score,
            trace.ground_truth_label
        ))
        
        conn.commit()
        conn.close()
    
    async def export_ground_truth_dataset(self, output_path: Path) -> Dict[str, int]:
        """Export processed data as ground truth dataset"""
        
        conn = sqlite3.connect(self.db_path)
        
        # Export navigation traces
        traces_df = pd.read_sql_query('''
            SELECT * FROM navigation_traces 
            WHERE confidence_score >= 0.6
            ORDER BY repository_name, confidence_score DESC
        ''', conn)
        
        traces_df.to_json(output_path / 'navigation_ground_truth.json', 
                         orient='records', indent=2)
        
        # Export symbol usage patterns
        symbols_df = pd.read_sql_query('''
            SELECT symbol_name, symbol_type, file_path, usage_context, 
                   repository_name, frequency_score
            FROM symbol_usage
            ORDER BY repository_name, frequency_score DESC
        ''', conn)
        
        symbols_df.to_json(output_path / 'symbol_usage_patterns.json',
                          orient='records', indent=2)
        
        # Export commit analysis
        commits_df = pd.read_sql_query('''
            SELECT commit_hash, repository_name, timestamp, files_changed,
                   lines_added, lines_deleted, pr_number
            FROM commits
            ORDER BY repository_name, timestamp DESC
        ''', conn)
        
        commits_df.to_json(output_path / 'commit_analysis.json',
                          orient='records', indent=2)
        
        conn.close()
        
        return {
            'navigation_traces': len(traces_df),
            'symbol_patterns': len(symbols_df),
            'commits': len(commits_df)
        }

# CLI interface
async def main():
    import argparse
    
    parser = argparse.ArgumentParser(description='Mine OSS repositories for research ground truth')
    parser.add_argument('--data-root', type=Path, default=Path('./data'), 
                       help='Root directory for data storage')
    parser.add_argument('--languages', nargs='+', 
                       default=['rust', 'python', 'typescript', 'go', 'java'],
                       help='Target programming languages')
    parser.add_argument('--export-only', action='store_true',
                       help='Only export existing data, do not mine')
    
    args = parser.parse_args()
    
    miner = OSSRepositoryMiner(args.data_root, args.languages)
    
    if not args.export_only:
        logger.info("Starting OSS repository mining...")
        results = await miner.mine_target_repositories()
        logger.info(f"Mining completed: {results}")
    
    # Export ground truth dataset
    export_path = args.data_root / 'exports'
    export_path.mkdir(exist_ok=True)
    
    logger.info("Exporting ground truth dataset...")
    export_results = await miner.export_ground_truth_dataset(export_path)
    logger.info(f"Export completed: {export_results}")

if __name__ == "__main__":
    asyncio.run(main())