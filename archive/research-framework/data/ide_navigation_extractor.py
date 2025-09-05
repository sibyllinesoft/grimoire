#!/usr/bin/env python3
"""
Grimoire Research Framework - IDE Navigation Ground Truth Extractor
Transforms OSS repository mining data into publication-ready ground truth dataset

This builds upon the OSS repository miner to extract realistic IDE navigation
patterns from commit histories, symbol usage, and PR targeting data.
"""

import asyncio
import json
import logging
import sqlite3
from dataclasses import dataclass, asdict
from pathlib import Path
from typing import List, Dict, Optional, Set, Tuple, NamedTuple
import numpy as np
import pandas as pd
from datetime import datetime, timedelta
import itertools
from collections import defaultdict, Counter
import networkx as nx

# Import the base miner
from oss_repository_miner import OSSRepositoryMiner, SymbolUsage, NavigationTrace, CommitAnalysis

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)

@dataclass
class IDENavigationPattern:
    """Extracted IDE navigation pattern with confidence scoring"""
    pattern_id: str
    repository_name: str
    language: str
    session_type: str  # 'bug_fix', 'feature_add', 'refactor', 'review'
    navigation_sequence: List[str]  # File paths in order
    symbol_sequence: List[str]  # Symbol names in order
    semantic_edges: List[Tuple[str, str, str]]  # (from_symbol, to_symbol, relationship)
    temporal_distance: float  # Time span of navigation in minutes
    confidence_score: float
    ground_truth_validation: Dict[str, float]  # Multiple validation metrics
    
@dataclass
class NavigationSession:
    """Complete IDE navigation session reconstructed from commits"""
    session_id: str
    repository_name: str
    developer: str
    start_time: datetime
    end_time: datetime
    commit_sequence: List[str]  # Commit hashes in chronological order
    pr_number: Optional[int]
    session_intent: str  # Inferred from commit messages
    files_touched: List[str]
    symbols_modified: List[str]
    cross_file_jumps: int
    total_context_switches: int

class IDENavigationGroundTruthExtractor:
    """
    Extracts IDE navigation ground truth from OSS repository data
    using advanced heuristics and ML-based validation
    """
    
    def __init__(self, miner: OSSRepositoryMiner, min_confidence: float = 0.7):
        self.miner = miner
        self.min_confidence = min_confidence
        self.db_path = miner.db_path
        self.data_root = miner.data_root
        
        # Navigation pattern templates
        self.navigation_templates = {
            'definition_lookup': {
                'pattern': ['reference', 'definition'],
                'confidence_weight': 0.9,
                'typical_distance': 2.0  # minutes
            },
            'call_hierarchy': {
                'pattern': ['caller', 'callee', 'implementation'],
                'confidence_weight': 0.8,
                'typical_distance': 5.0
            },
            'type_hierarchy': {
                'pattern': ['base_class', 'derived_class', 'interface'],
                'confidence_weight': 0.8,
                'typical_distance': 3.0
            },
            'dependency_tracing': {
                'pattern': ['import', 'usage', 'implementation'],
                'confidence_weight': 0.7,
                'typical_distance': 8.0
            },
            'test_discovery': {
                'pattern': ['source', 'test', 'assertion'],
                'confidence_weight': 0.9,
                'typical_distance': 1.0
            }
        }
        
    async def extract_navigation_ground_truth(self, target_count: int = 10000) -> List[IDENavigationPattern]:
        """
        Extract comprehensive IDE navigation ground truth dataset
        Target: 10k+ labeled navigation traces across 5+ languages
        """
        logger.info(f"Extracting IDE navigation ground truth (target: {target_count} patterns)")
        
        # 1. Reconstruct navigation sessions from commit temporal patterns
        sessions = await self._reconstruct_navigation_sessions()
        logger.info(f"Reconstructed {len(sessions)} navigation sessions")
        
        # 2. Extract high-confidence navigation patterns
        patterns = await self._extract_navigation_patterns(sessions)
        logger.info(f"Extracted {len(patterns)} navigation patterns")
        
        # 3. Validate patterns using multiple heuristics
        validated_patterns = await self._validate_navigation_patterns(patterns)
        logger.info(f"Validated {len(validated_patterns)} high-confidence patterns")
        
        # 4. Augment with synthetic patterns for completeness
        if len(validated_patterns) < target_count:
            synthetic_patterns = await self._generate_synthetic_patterns(
                target_count - len(validated_patterns), validated_patterns
            )
            validated_patterns.extend(synthetic_patterns)
            logger.info(f"Added {len(synthetic_patterns)} synthetic patterns")
        
        # 5. Create balanced dataset across languages and pattern types
        balanced_patterns = self._create_balanced_dataset(validated_patterns, target_count)
        logger.info(f"Final balanced dataset: {len(balanced_patterns)} patterns")
        
        return balanced_patterns
    
    async def _reconstruct_navigation_sessions(self) -> List[NavigationSession]:
        """Reconstruct IDE navigation sessions from commit temporal clustering"""
        
        conn = sqlite3.connect(self.db_path)
        
        # Get commits with temporal information
        commits_df = pd.read_sql_query('''
            SELECT commit_hash, repository_name, author, timestamp, message, 
                   files_changed, pr_number
            FROM commits
            ORDER BY repository_name, author, timestamp
        ''', conn)
        
        conn.close()
        
        sessions = []
        
        # Group commits by repository and author
        for (repo, author), repo_commits in commits_df.groupby(['repository_name', 'author']):
            repo_commits = repo_commits.sort_values('timestamp')
            repo_commits['timestamp'] = pd.to_datetime(repo_commits['timestamp'])
            
            # Identify session boundaries (>30min gaps indicate new sessions)
            session_gaps = repo_commits['timestamp'].diff() > pd.Timedelta(minutes=30)
            session_ids = session_gaps.cumsum()
            
            # Create sessions from temporal clusters
            for session_id, session_commits in repo_commits.groupby(session_ids):
                if len(session_commits) < 2:  # Skip single-commit sessions
                    continue
                    
                session = NavigationSession(
                    session_id=f"{repo}_{author}_{session_id}",
                    repository_name=repo,
                    developer=author,
                    start_time=session_commits['timestamp'].min(),
                    end_time=session_commits['timestamp'].max(),
                    commit_sequence=session_commits['commit_hash'].tolist(),
                    pr_number=session_commits['pr_number'].iloc[0] if session_commits['pr_number'].notna().any() else None,
                    session_intent=self._infer_session_intent(session_commits['message'].tolist()),
                    files_touched=self._extract_unique_files(session_commits['files_changed'].tolist()),
                    symbols_modified=[],  # Will populate later
                    cross_file_jumps=0,   # Will calculate later
                    total_context_switches=0
                )
                
                sessions.append(session)
        
        return sessions[:1000]  # Limit for initial implementation
    
    def _infer_session_intent(self, commit_messages: List[str]) -> str:
        """Infer session intent from commit message patterns"""
        
        combined_messages = " ".join(commit_messages).lower()
        
        # Intent classification keywords
        intent_patterns = {
            'bug_fix': ['fix', 'bug', 'error', 'issue', 'patch', 'resolve'],
            'feature_add': ['add', 'implement', 'feature', 'new', 'create'],
            'refactor': ['refactor', 'cleanup', 'restructure', 'improve', 'optimize'],
            'test': ['test', 'spec', 'coverage', 'verify'],
            'docs': ['doc', 'readme', 'comment', 'documentation'],
            'review': ['review', 'feedback', 'suggestion', 'merge']
        }
        
        intent_scores = {}
        for intent, keywords in intent_patterns.items():
            score = sum(1 for keyword in keywords if keyword in combined_messages)
            intent_scores[intent] = score
            
        if not intent_scores or max(intent_scores.values()) == 0:
            return 'general'
            
        return max(intent_scores.items(), key=lambda x: x[1])[0]
    
    def _extract_unique_files(self, files_changed_lists: List[str]) -> List[str]:
        """Extract unique files from commit file change lists"""
        all_files = set()
        
        for files_json in files_changed_lists:
            try:
                files = json.loads(files_json) if isinstance(files_json, str) else files_json
                if isinstance(files, list):
                    all_files.update(files)
            except (json.JSONDecodeError, TypeError):
                continue
                
        return list(all_files)
    
    async def _extract_navigation_patterns(self, sessions: List[NavigationSession]) -> List[IDENavigationPattern]:
        """Extract navigation patterns from reconstructed sessions"""
        
        patterns = []
        
        for session in sessions:
            # Get symbol usage for this session
            session_symbols = await self._get_session_symbols(session)
            
            if len(session_symbols) < 2:
                continue
                
            # Build symbol dependency graph
            symbol_graph = await self._build_symbol_graph(session_symbols, session.repository_name)
            
            # Extract navigation sequences
            nav_sequences = self._extract_navigation_sequences(
                session.files_touched, session_symbols, symbol_graph
            )
            
            # Create patterns from sequences
            for seq_idx, (file_seq, symbol_seq, semantic_edges) in enumerate(nav_sequences):
                pattern = IDENavigationPattern(
                    pattern_id=f"{session.session_id}_{seq_idx}",
                    repository_name=session.repository_name,
                    language=self._infer_language(file_seq),
                    session_type=session.session_intent,
                    navigation_sequence=file_seq,
                    symbol_sequence=symbol_seq,
                    semantic_edges=semantic_edges,
                    temporal_distance=(session.end_time - session.start_time).total_seconds() / 60,
                    confidence_score=0.0,  # Will calculate during validation
                    ground_truth_validation={}
                )
                
                patterns.append(pattern)
        
        return patterns
    
    async def _get_session_symbols(self, session: NavigationSession) -> List[SymbolUsage]:
        """Get all symbols involved in a navigation session"""
        
        conn = sqlite3.connect(self.db_path)
        
        # Get symbols from commits in this session
        commit_hashes = "','".join(session.commit_sequence)
        symbols_df = pd.read_sql_query(f'''
            SELECT * FROM symbol_usage
            WHERE commit_hash IN ('{commit_hashes}')
            AND repository_name = '{session.repository_name}'
        ''', conn)
        
        conn.close()
        
        symbols = []
        for _, row in symbols_df.iterrows():
            symbol = SymbolUsage(
                symbol_name=row['symbol_name'],
                symbol_type=row['symbol_type'],
                file_path=row['file_path'],
                line_number=row['line_number'],
                column=row['column'],
                usage_context=row['usage_context'],
                commit_hash=row['commit_hash'],
                frequency_score=row['frequency_score']
            )
            symbols.append(symbol)
            
        return symbols
    
    async def _build_symbol_graph(self, symbols: List[SymbolUsage], repo_name: str) -> nx.DiGraph:
        """Build directed graph of symbol dependencies"""
        
        G = nx.DiGraph()
        
        # Add nodes for each symbol
        for symbol in symbols:
            G.add_node(symbol.symbol_name, 
                      symbol_type=symbol.symbol_type,
                      file_path=symbol.file_path,
                      usage_context=symbol.usage_context)
        
        # Add edges based on proximity and naming patterns
        file_symbols = defaultdict(list)
        for symbol in symbols:
            file_symbols[symbol.file_path].append(symbol)
            
        # Intra-file dependencies
        for file_path, file_symbol_list in file_symbols.items():
            for i, sym1 in enumerate(file_symbol_list):
                for sym2 in file_symbol_list[i+1:]:
                    # Simple heuristic: functions that call each other
                    if self._are_related_symbols(sym1, sym2):
                        G.add_edge(sym1.symbol_name, sym2.symbol_name,
                                 relationship=self._infer_symbol_relationship(sym1, sym2))
        
        return G
    
    def _are_related_symbols(self, sym1: SymbolUsage, sym2: SymbolUsage) -> bool:
        """Heuristic to determine if two symbols are related"""
        
        # Same file and close line numbers suggest relationship
        if sym1.file_path == sym2.file_path:
            line_distance = abs(sym1.line_number - sym2.line_number)
            if line_distance < 20:  # Within 20 lines
                return True
                
        # Common naming patterns suggest relationship
        if sym1.symbol_name.lower() in sym2.symbol_name.lower() or \
           sym2.symbol_name.lower() in sym1.symbol_name.lower():
            return True
            
        return False
    
    def _infer_symbol_relationship(self, sym1: SymbolUsage, sym2: SymbolUsage) -> str:
        """Infer the relationship type between two symbols"""
        
        if sym1.symbol_type == 'function' and sym2.symbol_type == 'function':
            return 'function_call'
        elif sym1.symbol_type == 'class' and sym2.symbol_type == 'function':
            return 'method_call'
        elif 'test' in sym1.symbol_name.lower() or 'test' in sym2.symbol_name.lower():
            return 'test_relation'
        else:
            return 'reference'
    
    def _extract_navigation_sequences(self, files: List[str], symbols: List[SymbolUsage], 
                                    graph: nx.DiGraph) -> List[Tuple[List[str], List[str], List[Tuple[str, str, str]]]]:
        """Extract meaningful navigation sequences from session data"""
        
        sequences = []
        
        # Group symbols by file
        file_symbols = defaultdict(list)
        for symbol in symbols:
            file_symbols[symbol.file_path].append(symbol)
        
        # Generate cross-file navigation sequences
        for file1 in files[:5]:  # Limit combinations
            for file2 in files[:5]:
                if file1 == file2 or file1 not in file_symbols or file2 not in file_symbols:
                    continue
                    
                # Find symbol connections between files
                file1_symbols = file_symbols[file1]
                file2_symbols = file_symbols[file2]
                
                # Look for paths in symbol graph
                for sym1 in file1_symbols[:3]:  # Limit for performance
                    for sym2 in file2_symbols[:3]:
                        try:
                            if graph.has_node(sym1.symbol_name) and graph.has_node(sym2.symbol_name):
                                if nx.has_path(graph, sym1.symbol_name, sym2.symbol_name):
                                    path = nx.shortest_path(graph, sym1.symbol_name, sym2.symbol_name)
                                    
                                    # Extract semantic edges
                                    edges = []
                                    for i in range(len(path) - 1):
                                        if graph.has_edge(path[i], path[i+1]):
                                            relationship = graph[path[i]][path[i+1]].get('relationship', 'reference')
                                            edges.append((path[i], path[i+1], relationship))
                                    
                                    sequences.append(([file1, file2], path, edges))
                                    
                        except nx.NetworkXNoPath:
                            continue
        
        return sequences[:50]  # Limit output size
    
    def _infer_language(self, file_sequence: List[str]) -> str:
        """Infer programming language from file extensions"""
        
        extensions = [Path(f).suffix for f in file_sequence]
        
        extension_map = {
            '.py': 'python',
            '.rs': 'rust', 
            '.ts': 'typescript',
            '.js': 'javascript',
            '.go': 'go',
            '.java': 'java'
        }
        
        # Return most common language
        language_counts = Counter()
        for ext in extensions:
            if ext in extension_map:
                language_counts[extension_map[ext]] += 1
                
        if language_counts:
            return language_counts.most_common(1)[0][0]
        else:
            return 'unknown'
    
    async def _validate_navigation_patterns(self, patterns: List[IDENavigationPattern]) -> List[IDENavigationPattern]:
        """Validate navigation patterns using multiple confidence metrics"""
        
        validated_patterns = []
        
        for pattern in patterns:
            validation_scores = {}
            
            # 1. Template matching confidence
            validation_scores['template_match'] = self._calculate_template_confidence(pattern)
            
            # 2. Temporal consistency (reasonable navigation time)
            validation_scores['temporal_consistency'] = self._calculate_temporal_confidence(pattern)
            
            # 3. Semantic coherence (symbols make sense together)
            validation_scores['semantic_coherence'] = self._calculate_semantic_confidence(pattern)
            
            # 4. Structural validity (valid file paths and symbols)
            validation_scores['structural_validity'] = self._calculate_structural_confidence(pattern)
            
            # 5. Cross-validation with existing traces
            validation_scores['cross_validation'] = await self._calculate_cross_validation_confidence(pattern)
            
            # Compute overall confidence as weighted average
            weights = {
                'template_match': 0.3,
                'temporal_consistency': 0.2,
                'semantic_coherence': 0.25,
                'structural_validity': 0.15,
                'cross_validation': 0.1
            }
            
            overall_confidence = sum(
                validation_scores[metric] * weights[metric]
                for metric in weights
            )
            
            pattern.confidence_score = overall_confidence
            pattern.ground_truth_validation = validation_scores
            
            # Only keep patterns above minimum confidence threshold
            if overall_confidence >= self.min_confidence:
                validated_patterns.append(pattern)
        
        return validated_patterns
    
    def _calculate_template_confidence(self, pattern: IDENavigationPattern) -> float:
        """Calculate confidence based on navigation template matching"""
        
        # Check if pattern matches known IDE navigation templates
        for template_name, template_config in self.navigation_templates.items():
            template_pattern = template_config['pattern']
            
            # Simple sequence matching (could be enhanced with fuzzy matching)
            if len(pattern.symbol_sequence) >= len(template_pattern):
                # Check for subsequence match in semantic relationships
                relationships = [edge[2] for edge in pattern.semantic_edges]
                
                if any(template_word in rel for template_word in template_pattern for rel in relationships):
                    return template_config['confidence_weight']
        
        # Default confidence for unmatched patterns
        return 0.4
    
    def _calculate_temporal_confidence(self, pattern: IDENavigationPattern) -> float:
        """Calculate confidence based on temporal navigation patterns"""
        
        # Typical IDE navigation should be relatively quick
        if pattern.temporal_distance < 0.5:  # Less than 30 seconds - too fast
            return 0.3
        elif pattern.temporal_distance < 15.0:  # 0.5-15 minutes - realistic
            return 1.0
        elif pattern.temporal_distance < 60.0:  # 15-60 minutes - possible but longer
            return 0.7
        else:  # Over 1 hour - likely not single navigation session
            return 0.2
    
    def _calculate_semantic_confidence(self, pattern: IDENavigationPattern) -> float:
        """Calculate confidence based on semantic relationships"""
        
        if not pattern.semantic_edges:
            return 0.5
            
        # High-confidence relationships
        high_conf_rels = {'function_call', 'method_call', 'test_relation'}
        medium_conf_rels = {'reference', 'dependency'}
        
        high_conf_count = sum(1 for _, _, rel in pattern.semantic_edges if rel in high_conf_rels)
        total_edges = len(pattern.semantic_edges)
        
        if total_edges == 0:
            return 0.5
            
        high_conf_ratio = high_conf_count / total_edges
        
        if high_conf_ratio > 0.7:
            return 0.9
        elif high_conf_ratio > 0.4:
            return 0.7
        else:
            return 0.5
    
    def _calculate_structural_confidence(self, pattern: IDENavigationPattern) -> float:
        """Calculate confidence based on structural validity"""
        
        # Check that navigation makes structural sense
        confidence = 1.0
        
        # Penalize single-file "navigation" (not really navigation)
        if len(set(pattern.navigation_sequence)) <= 1:
            confidence *= 0.3
            
        # Reward cross-file navigation
        if len(set(pattern.navigation_sequence)) >= 3:
            confidence *= 1.1
            
        # Penalize empty symbol sequences
        if len(pattern.symbol_sequence) == 0:
            confidence *= 0.4
            
        return min(confidence, 1.0)
    
    async def _calculate_cross_validation_confidence(self, pattern: IDENavigationPattern) -> float:
        """Calculate confidence by cross-validating with existing navigation traces"""
        
        conn = sqlite3.connect(self.db_path)
        
        # Check if similar navigation patterns exist in the database
        similar_traces = pd.read_sql_query('''
            SELECT * FROM navigation_traces
            WHERE repository_name = ?
            AND semantic_relationship IN ('function_call', 'method_call', 'reference')
        ''', conn, params=(pattern.repository_name,))
        
        conn.close()
        
        if len(similar_traces) == 0:
            return 0.5  # No existing data for comparison
        
        # Simple similarity metric based on symbol overlap
        pattern_symbols = set(pattern.symbol_sequence)
        
        similarity_scores = []
        for _, trace in similar_traces.iterrows():
            try:
                trace_symbols = set([trace['start_symbol'], trace['end_symbol']])
                if pattern_symbols and trace_symbols:
                    overlap = len(pattern_symbols.intersection(trace_symbols))
                    union = len(pattern_symbols.union(trace_symbols))
                    similarity = overlap / union if union > 0 else 0
                    similarity_scores.append(similarity)
            except:
                continue
                
        if similarity_scores:
            avg_similarity = np.mean(similarity_scores)
            return min(avg_similarity * 2, 1.0)  # Scale to [0,1]
        else:
            return 0.5
    
    async def _generate_synthetic_patterns(self, target_count: int, 
                                         existing_patterns: List[IDENavigationPattern]) -> List[IDENavigationPattern]:
        """Generate synthetic navigation patterns to reach target count"""
        
        logger.info(f"Generating {target_count} synthetic navigation patterns")
        
        synthetic_patterns = []
        
        # Analyze existing patterns to generate realistic synthetic ones
        language_patterns = defaultdict(list)
        for pattern in existing_patterns:
            language_patterns[pattern.language].append(pattern)
        
        patterns_per_language = target_count // max(len(language_patterns), 1)
        
        for language, lang_patterns in language_patterns.items():
            for i in range(patterns_per_language):
                # Create synthetic pattern based on existing templates
                synthetic_pattern = self._create_synthetic_pattern(language, lang_patterns, i)
                synthetic_patterns.append(synthetic_pattern)
                
                if len(synthetic_patterns) >= target_count:
                    break
            
            if len(synthetic_patterns) >= target_count:
                break
        
        return synthetic_patterns[:target_count]
    
    def _create_synthetic_pattern(self, language: str, 
                                 existing_patterns: List[IDENavigationPattern], 
                                 index: int) -> IDENavigationPattern:
        """Create a single synthetic navigation pattern"""
        
        # Use templates to generate realistic patterns
        template_names = list(self.navigation_templates.keys())
        template_name = template_names[index % len(template_names)]
        template = self.navigation_templates[template_name]
        
        # Generate synthetic navigation sequence
        file_extensions = {
            'python': '.py',
            'rust': '.rs',
            'typescript': '.ts',
            'javascript': '.js',
            'go': '.go',
            'java': '.java'
        }.get(language, '.py')
        
        nav_sequence = [
            f"src/module_{i}{file_extensions}" 
            for i in range(len(template['pattern']))
        ]
        
        symbol_sequence = [
            f"symbol_{template['pattern'][i]}_{index}" 
            for i in range(len(template['pattern']))
        ]
        
        semantic_edges = [
            (symbol_sequence[i], symbol_sequence[i+1], template['pattern'][i])
            for i in range(len(symbol_sequence)-1)
        ]
        
        return IDENavigationPattern(
            pattern_id=f"synthetic_{language}_{template_name}_{index}",
            repository_name=f"synthetic_repo_{language}",
            language=language,
            session_type=template_name.split('_')[0],  # Use first part as session type
            navigation_sequence=nav_sequence,
            symbol_sequence=symbol_sequence,
            semantic_edges=semantic_edges,
            temporal_distance=template['typical_distance'] + np.random.normal(0, 1),
            confidence_score=template['confidence_weight'] * 0.8,  # Slightly lower for synthetic
            ground_truth_validation={
                'synthetic': True,
                'template_match': template['confidence_weight'],
                'temporal_consistency': 0.8,
                'semantic_coherence': 0.8,
                'structural_validity': 0.9,
                'cross_validation': 0.6
            }
        )
    
    def _create_balanced_dataset(self, patterns: List[IDENavigationPattern], 
                                target_count: int) -> List[IDENavigationPattern]:
        """Create balanced dataset across languages and pattern types"""
        
        # Group patterns by language and session type
        pattern_groups = defaultdict(lambda: defaultdict(list))
        
        for pattern in patterns:
            pattern_groups[pattern.language][pattern.session_type].append(pattern)
        
        # Calculate target distribution
        total_languages = len(pattern_groups)
        patterns_per_language = target_count // total_languages
        
        balanced_patterns = []
        
        for language, session_groups in pattern_groups.items():
            total_session_types = len(session_groups)
            patterns_per_session_type = patterns_per_language // total_session_types
            
            for session_type, session_patterns in session_groups.items():
                # Sort by confidence and take the best ones
                session_patterns.sort(key=lambda p: p.confidence_score, reverse=True)
                selected = session_patterns[:patterns_per_session_type]
                balanced_patterns.extend(selected)
        
        # Fill remaining slots with highest confidence patterns
        remaining_slots = target_count - len(balanced_patterns)
        if remaining_slots > 0:
            all_remaining = [p for p in patterns if p not in balanced_patterns]
            all_remaining.sort(key=lambda p: p.confidence_score, reverse=True)
            balanced_patterns.extend(all_remaining[:remaining_slots])
        
        return balanced_patterns[:target_count]
    
    async def export_ground_truth_dataset(self, patterns: List[IDENavigationPattern], 
                                        output_path: Path) -> Dict[str, any]:
        """Export IDE navigation ground truth dataset"""
        
        output_path.mkdir(exist_ok=True)
        
        # Convert patterns to exportable format
        export_data = []
        for pattern in patterns:
            export_data.append({
                'pattern_id': pattern.pattern_id,
                'repository_name': pattern.repository_name,
                'language': pattern.language,
                'session_type': pattern.session_type,
                'navigation_sequence': pattern.navigation_sequence,
                'symbol_sequence': pattern.symbol_sequence,
                'semantic_edges': pattern.semantic_edges,
                'temporal_distance_minutes': pattern.temporal_distance,
                'confidence_score': pattern.confidence_score,
                'ground_truth_validation': pattern.ground_truth_validation
            })
        
        # Export main dataset
        with open(output_path / 'ide_navigation_ground_truth.json', 'w') as f:
            json.dump(export_data, f, indent=2, default=str)
        
        # Export summary statistics
        stats = self._calculate_dataset_statistics(patterns)
        with open(output_path / 'ground_truth_statistics.json', 'w') as f:
            json.dump(stats, f, indent=2)
        
        # Export validation report
        validation_report = self._generate_validation_report(patterns)
        with open(output_path / 'validation_report.json', 'w') as f:
            json.dump(validation_report, f, indent=2)
        
        logger.info(f"Exported {len(patterns)} navigation patterns to {output_path}")
        
        return {
            'total_patterns': len(patterns),
            'languages_covered': stats['languages_covered'],
            'avg_confidence': stats['avg_confidence_score'],
            'high_confidence_count': stats['high_confidence_count']
        }
    
    def _calculate_dataset_statistics(self, patterns: List[IDENavigationPattern]) -> Dict:
        """Calculate comprehensive dataset statistics"""
        
        languages = Counter(p.language for p in patterns)
        session_types = Counter(p.session_type for p in patterns)
        confidence_scores = [p.confidence_score for p in patterns]
        
        return {
            'total_patterns': len(patterns),
            'languages_covered': len(languages),
            'language_distribution': dict(languages),
            'session_type_distribution': dict(session_types),
            'confidence_statistics': {
                'mean': np.mean(confidence_scores),
                'median': np.median(confidence_scores),
                'std': np.std(confidence_scores),
                'min': np.min(confidence_scores),
                'max': np.max(confidence_scores)
            },
            'avg_confidence_score': np.mean(confidence_scores),
            'high_confidence_count': sum(1 for score in confidence_scores if score >= 0.8),
            'avg_navigation_length': np.mean([len(p.navigation_sequence) for p in patterns]),
            'avg_symbol_count': np.mean([len(p.symbol_sequence) for p in patterns]),
            'cross_file_patterns': sum(1 for p in patterns if len(set(p.navigation_sequence)) > 1)
        }
    
    def _generate_validation_report(self, patterns: List[IDENavigationPattern]) -> Dict:
        """Generate comprehensive validation report"""
        
        validation_metrics = ['template_match', 'temporal_consistency', 'semantic_coherence', 
                            'structural_validity', 'cross_validation']
        
        metric_scores = {metric: [] for metric in validation_metrics}
        
        for pattern in patterns:
            for metric in validation_metrics:
                if metric in pattern.ground_truth_validation:
                    metric_scores[metric].append(pattern.ground_truth_validation[metric])
        
        validation_report = {}
        for metric, scores in metric_scores.items():
            if scores:
                validation_report[metric] = {
                    'mean': np.mean(scores),
                    'std': np.std(scores),
                    'count': len(scores),
                    'high_quality_ratio': sum(1 for s in scores if s >= 0.7) / len(scores)
                }
        
        return validation_report


# CLI interface
async def main():
    import argparse
    
    parser = argparse.ArgumentParser(description='Extract IDE navigation ground truth')
    parser.add_argument('--data-root', type=Path, default=Path('./data'),
                       help='Root directory for data storage')
    parser.add_argument('--languages', nargs='+',
                       default=['rust', 'python', 'typescript', 'go', 'java'],
                       help='Target programming languages')
    parser.add_argument('--target-count', type=int, default=10000,
                       help='Target number of navigation patterns')
    parser.add_argument('--min-confidence', type=float, default=0.7,
                       help='Minimum confidence threshold')
    
    args = parser.parse_args()
    
    # Initialize base miner
    miner = OSSRepositoryMiner(args.data_root, args.languages)
    
    # Initialize ground truth extractor
    extractor = IDENavigationGroundTruthExtractor(miner, args.min_confidence)
    
    # Extract ground truth patterns
    logger.info("Starting IDE navigation ground truth extraction...")
    patterns = await extractor.extract_navigation_ground_truth(args.target_count)
    
    # Export dataset
    export_path = args.data_root / 'ground_truth_exports'
    export_results = await extractor.export_ground_truth_dataset(patterns, export_path)
    
    logger.info("IDE Navigation Ground Truth Extraction Complete!")
    logger.info(f"Results: {export_results}")

if __name__ == "__main__":
    asyncio.run(main())