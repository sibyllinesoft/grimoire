#!/usr/bin/env python3
"""
Failure Analysis Framework with Error Categorization and Reliability Bins

Implements comprehensive failure analysis including error categorization,
reliability scoring, calibration metrics, and root cause analysis.
"""

import json
import logging
import statistics
from pathlib import Path
from dataclasses import dataclass, asdict
from typing import List, Dict, Any, Tuple, Optional, Set
import numpy as np
from scipy import stats
from collections import defaultdict, Counter
import matplotlib.pyplot as plt
import seaborn as sns
from sklearn.calibration import calibration_curve
from sklearn.metrics import brier_score_loss, log_loss

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)

@dataclass
class FailureInstance:
    """Single failure case with detailed context."""
    failure_id: str
    tool_name: str
    language: str
    query_type: str
    query_text: str
    error_category: str
    error_subcategory: str
    severity: str  # 'critical', 'major', 'minor'
    confidence_score: float
    expected_result: Any
    actual_result: Any
    error_message: str
    context: Dict[str, Any]
    root_cause: str
    reproducible: bool
    timestamp: str

@dataclass
class ErrorCategory:
    """Error category definition with patterns."""
    name: str
    description: str
    patterns: List[str]
    severity_distribution: Dict[str, float]
    typical_causes: List[str]
    mitigation_strategies: List[str]

@dataclass
class ReliabilityBin:
    """Reliability scoring bin."""
    bin_range: Tuple[float, float]
    bin_name: str
    expected_accuracy: float
    actual_accuracy: float
    sample_count: int
    calibration_error: float
    examples: List[str]

@dataclass
class CalibrationMetrics:
    """Calibration analysis metrics."""
    expected_calibration_error: float  # ECE
    maximum_calibration_error: float   # MCE
    brier_score: float
    log_loss_score: float
    reliability_diagram_data: Dict[str, List[float]]
    overconfidence_rate: float
    underconfidence_rate: float

@dataclass
class FailureAnalysisReport:
    """Complete failure analysis report."""
    total_failures: int
    failure_rate: float
    error_categories: List[ErrorCategory]
    reliability_bins: List[ReliabilityBin]
    calibration_metrics: CalibrationMetrics
    tool_comparison: Dict[str, Dict[str, float]]
    language_specific_issues: Dict[str, List[str]]
    systematic_patterns: List[Dict[str, Any]]
    recommendations: List[str]

class FailureAnalysisFramework:
    """Comprehensive failure analysis and reliability assessment framework."""
    
    def __init__(self, 
                 output_dir: str = "failure_analysis",
                 confidence_bins: int = 10):
        
        self.output_dir = Path(output_dir)
        self.confidence_bins = confidence_bins
        
        self.output_dir.mkdir(exist_ok=True, parents=True)
        
        # Define error categories with patterns
        self.error_categories = {
            'syntax_error': ErrorCategory(
                name='Syntax Error',
                description='Failures due to syntax parsing issues',
                patterns=['syntax error', 'parse error', 'invalid syntax', 'unexpected token'],
                severity_distribution={'critical': 0.6, 'major': 0.3, 'minor': 0.1},
                typical_causes=['malformed code', 'unsupported language features', 'encoding issues'],
                mitigation_strategies=['improved parser', 'syntax validation', 'error recovery']
            ),
            
            'semantic_mismatch': ErrorCategory(
                name='Semantic Mismatch',
                description='Correct syntax but wrong semantic understanding',
                patterns=['wrong match', 'incorrect result', 'semantic error', 'context mismatch'],
                severity_distribution={'critical': 0.2, 'major': 0.6, 'minor': 0.2},
                typical_causes=['ambiguous queries', 'context limitations', 'semantic complexity'],
                mitigation_strategies=['better semantic analysis', 'context enhancement', 'query refinement']
            ),
            
            'performance_timeout': ErrorCategory(
                name='Performance Timeout',
                description='Failures due to performance timeouts',
                patterns=['timeout', 'too slow', 'performance', 'exceeded time limit'],
                severity_distribution={'critical': 0.8, 'major': 0.2, 'minor': 0.0},
                typical_causes=['large codebases', 'complex queries', 'inefficient algorithms'],
                mitigation_strategies=['optimization', 'caching', 'parallel processing', 'time limits']
            ),
            
            'resource_exhaustion': ErrorCategory(
                name='Resource Exhaustion',
                description='Out of memory or other resource limits',
                patterns=['out of memory', 'resource limit', 'memory error', 'stack overflow'],
                severity_distribution={'critical': 0.9, 'major': 0.1, 'minor': 0.0},
                typical_causes=['memory leaks', 'unbounded growth', 'insufficient resources'],
                mitigation_strategies=['memory optimization', 'resource limits', 'garbage collection']
            ),
            
            'edge_case_failure': ErrorCategory(
                name='Edge Case Failure',
                description='Failures on unusual or boundary conditions',
                patterns=['edge case', 'boundary', 'unexpected input', 'corner case'],
                severity_distribution={'critical': 0.1, 'major': 0.5, 'minor': 0.4},
                typical_causes=['insufficient testing', 'incomplete specifications', 'rare conditions'],
                mitigation_strategies=['edge case testing', 'robustness improvement', 'input validation']
            ),
            
            'configuration_error': ErrorCategory(
                name='Configuration Error',
                description='Failures due to misconfiguration or setup issues',
                patterns=['config error', 'setup failure', 'initialization', 'configuration'],
                severity_distribution={'critical': 0.3, 'major': 0.5, 'minor': 0.2},
                typical_causes=['wrong settings', 'missing dependencies', 'environment issues'],
                mitigation_strategies=['better defaults', 'validation', 'auto-configuration']
            ),
            
            'unknown_failure': ErrorCategory(
                name='Unknown Failure',
                description='Failures that don\'t fit other categories',
                patterns=['unknown', 'unexpected', 'unhandled', 'generic error'],
                severity_distribution={'critical': 0.4, 'major': 0.4, 'minor': 0.2},
                typical_causes=['unhandled exceptions', 'new failure modes', 'complex interactions'],
                mitigation_strategies=['better logging', 'error reporting', 'systematic investigation']
            )
        }
        
        # Reliability bin definitions
        self.reliability_bin_ranges = [
            (0.0, 0.1, 'Very Low Confidence'),
            (0.1, 0.2, 'Low Confidence'),
            (0.2, 0.4, 'Low-Medium Confidence'),
            (0.4, 0.6, 'Medium Confidence'),
            (0.6, 0.8, 'Medium-High Confidence'),
            (0.8, 0.9, 'High Confidence'),
            (0.9, 1.0, 'Very High Confidence')
        ]
        
        logger.info("Failure analysis framework initialized")

    def analyze_failures(self, 
                        prediction_data: List[Dict[str, Any]], 
                        ground_truth_data: List[Dict[str, Any]]) -> FailureAnalysisReport:
        """Perform comprehensive failure analysis on prediction data."""
        logger.info("Starting comprehensive failure analysis...")
        
        # Extract failure instances
        failure_instances = self._extract_failure_instances(prediction_data, ground_truth_data)
        logger.info(f"Identified {len(failure_instances)} failure instances")
        
        # Categorize errors
        categorized_failures = self._categorize_failures(failure_instances)
        
        # Create reliability bins
        reliability_bins = self._create_reliability_bins(prediction_data, ground_truth_data)
        
        # Calculate calibration metrics
        calibration_metrics = self._calculate_calibration_metrics(prediction_data, ground_truth_data)
        
        # Analyze tool performance
        tool_comparison = self._analyze_tool_comparison(failure_instances, prediction_data)
        
        # Identify language-specific issues
        language_issues = self._identify_language_specific_issues(failure_instances)
        
        # Find systematic patterns
        systematic_patterns = self._find_systematic_patterns(failure_instances)
        
        # Generate recommendations
        recommendations = self._generate_recommendations(failure_instances, calibration_metrics)
        
        # Create report
        report = FailureAnalysisReport(
            total_failures=len(failure_instances),
            failure_rate=len(failure_instances) / len(prediction_data) if prediction_data else 0,
            error_categories=categorized_failures,
            reliability_bins=reliability_bins,
            calibration_metrics=calibration_metrics,
            tool_comparison=tool_comparison,
            language_specific_issues=language_issues,
            systematic_patterns=systematic_patterns,
            recommendations=recommendations
        )
        
        # Generate detailed report
        self._generate_failure_report(failure_instances, report)
        
        logger.info("Comprehensive failure analysis complete")
        return report

    def _extract_failure_instances(self, 
                                 prediction_data: List[Dict], 
                                 ground_truth_data: List[Dict]) -> List[FailureInstance]:
        """Extract failure instances by comparing predictions with ground truth."""
        failures = []
        
        # Create ground truth lookup
        gt_lookup = {item['query_id']: item for item in ground_truth_data}
        
        for i, pred in enumerate(prediction_data):
            query_id = pred.get('query_id', f'query_{i}')
            ground_truth = gt_lookup.get(query_id)
            
            if not ground_truth:
                # Missing ground truth is itself a failure
                failures.append(FailureInstance(
                    failure_id=f"missing_gt_{query_id}",
                    tool_name=pred.get('tool_name', 'unknown'),
                    language=pred.get('language', 'unknown'),
                    query_type=pred.get('query_type', 'unknown'),
                    query_text=pred.get('query_text', ''),
                    error_category='configuration_error',
                    error_subcategory='missing_ground_truth',
                    severity='major',
                    confidence_score=pred.get('confidence_score', 0.0),
                    expected_result='ground_truth_data',
                    actual_result=None,
                    error_message='No ground truth available for comparison',
                    context={'prediction_index': i},
                    root_cause='missing_test_data',
                    reproducible=True,
                    timestamp=pred.get('timestamp', '2024-09-04')
                ))
                continue
            
            # Check for various failure conditions
            is_failure, failure_details = self._is_failure(pred, ground_truth)
            
            if is_failure:
                failures.append(FailureInstance(
                    failure_id=f"failure_{query_id}",
                    tool_name=pred.get('tool_name', 'unknown'),
                    language=pred.get('language', 'unknown'),
                    query_type=pred.get('query_type', 'unknown'),
                    query_text=pred.get('query_text', ''),
                    error_category=failure_details['category'],
                    error_subcategory=failure_details['subcategory'],
                    severity=failure_details['severity'],
                    confidence_score=pred.get('confidence_score', 0.0),
                    expected_result=ground_truth.get('expected_matches', []),
                    actual_result=pred.get('matches', []),
                    error_message=failure_details['message'],
                    context={
                        'accuracy_score': pred.get('accuracy_score', 0.0),
                        'response_time': pred.get('response_time_ms', 0),
                        'query_complexity': pred.get('query_complexity', 'medium')
                    },
                    root_cause=failure_details['root_cause'],
                    reproducible=failure_details['reproducible'],
                    timestamp=pred.get('timestamp', '2024-09-04')
                ))
        
        return failures

    def _is_failure(self, prediction: Dict, ground_truth: Dict) -> Tuple[bool, Dict[str, Any]]:
        """Determine if a prediction constitutes a failure and categorize it."""
        
        # Check for explicit failure indicators
        if prediction.get('success', True) is False:
            return True, {
                'category': 'unknown_failure',
                'subcategory': 'explicit_failure',
                'severity': 'major',
                'message': prediction.get('error_message', 'Explicit failure reported'),
                'root_cause': 'system_error',
                'reproducible': True
            }
        
        # Check accuracy threshold
        accuracy = prediction.get('accuracy_score', 0.0)
        if accuracy < 0.3:  # Low accuracy threshold
            return True, {
                'category': 'semantic_mismatch',
                'subcategory': 'low_accuracy',
                'severity': 'major' if accuracy < 0.1 else 'minor',
                'message': f'Low accuracy score: {accuracy:.3f}',
                'root_cause': 'poor_matching_algorithm',
                'reproducible': True
            }
        
        # Check for timeout
        response_time = prediction.get('response_time_ms', 0)
        if response_time > 10000:  # 10 second timeout
            return True, {
                'category': 'performance_timeout',
                'subcategory': 'slow_response',
                'severity': 'critical' if response_time > 30000 else 'major',
                'message': f'Response time too slow: {response_time}ms',
                'root_cause': 'performance_bottleneck',
                'reproducible': True
            }
        
        # Check for empty results when results expected
        expected_matches = ground_truth.get('expected_matches', [])
        actual_matches = prediction.get('matches', [])
        
        if len(expected_matches) > 0 and len(actual_matches) == 0:
            return True, {
                'category': 'semantic_mismatch',
                'subcategory': 'no_matches_found',
                'severity': 'major',
                'message': f'No matches found but {len(expected_matches)} expected',
                'root_cause': 'insufficient_recall',
                'reproducible': True
            }
        
        # Check for too many false positives
        if len(actual_matches) > len(expected_matches) * 3:  # 3x more results than expected
            return True, {
                'category': 'semantic_mismatch',
                'subcategory': 'too_many_matches',
                'severity': 'minor',
                'message': f'Too many matches: {len(actual_matches)} vs {len(expected_matches)} expected',
                'root_cause': 'insufficient_precision',
                'reproducible': True
            }
        
        # Check confidence calibration issues
        confidence = prediction.get('confidence_score', 0.5)
        if confidence > 0.9 and accuracy < 0.5:  # High confidence, low accuracy
            return True, {
                'category': 'edge_case_failure',
                'subcategory': 'overconfident_prediction',
                'severity': 'minor',
                'message': f'High confidence ({confidence:.3f}) but low accuracy ({accuracy:.3f})',
                'root_cause': 'poorly_calibrated_confidence',
                'reproducible': False
            }
        
        return False, {}

    def _categorize_failures(self, failure_instances: List[FailureInstance]) -> List[ErrorCategory]:
        """Categorize failures and update error category statistics."""
        category_counts = Counter(f.error_category for f in failure_instances)
        categorized = []
        
        for category_name, category_def in self.error_categories.items():
            count = category_counts.get(category_name, 0)
            
            if count > 0:
                # Update category with actual failure data
                category_failures = [f for f in failure_instances if f.error_category == category_name]
                
                # Calculate actual severity distribution
                severity_counts = Counter(f.severity for f in category_failures)
                total_failures = len(category_failures)
                actual_severity_dist = {
                    severity: count / total_failures 
                    for severity, count in severity_counts.items()
                }
                
                # Update category
                updated_category = ErrorCategory(
                    name=category_def.name,
                    description=category_def.description,
                    patterns=category_def.patterns,
                    severity_distribution=actual_severity_dist,
                    typical_causes=category_def.typical_causes,
                    mitigation_strategies=category_def.mitigation_strategies
                )
                
                categorized.append(updated_category)
        
        return categorized

    def _create_reliability_bins(self, 
                                prediction_data: List[Dict], 
                                ground_truth_data: List[Dict]) -> List[ReliabilityBin]:
        """Create reliability bins for calibration analysis."""
        
        # Extract confidence scores and accuracies
        confidence_accuracy_pairs = []
        gt_lookup = {item['query_id']: item for item in ground_truth_data}
        
        for pred in prediction_data:
            query_id = pred.get('query_id', 'unknown')
            confidence = pred.get('confidence_score', 0.5)
            accuracy = pred.get('accuracy_score', 0.0)
            
            if query_id in gt_lookup:
                confidence_accuracy_pairs.append((confidence, accuracy, query_id))
        
        # Create bins
        bins = []
        for min_conf, max_conf, bin_name in self.reliability_bin_ranges:
            # Find predictions in this confidence range
            bin_data = [
                (conf, acc, qid) for conf, acc, qid in confidence_accuracy_pairs
                if min_conf <= conf < max_conf
            ]
            
            if bin_data:
                confidences = [conf for conf, _, _ in bin_data]
                accuracies = [acc for _, acc, _ in bin_data]
                query_ids = [qid for _, _, qid in bin_data]
                
                expected_accuracy = statistics.mean(confidences)
                actual_accuracy = statistics.mean(accuracies)
                calibration_error = abs(expected_accuracy - actual_accuracy)
                
                bins.append(ReliabilityBin(
                    bin_range=(min_conf, max_conf),
                    bin_name=bin_name,
                    expected_accuracy=expected_accuracy,
                    actual_accuracy=actual_accuracy,
                    sample_count=len(bin_data),
                    calibration_error=calibration_error,
                    examples=query_ids[:5]  # First 5 examples
                ))
        
        return bins

    def _calculate_calibration_metrics(self, 
                                     prediction_data: List[Dict], 
                                     ground_truth_data: List[Dict]) -> CalibrationMetrics:
        """Calculate comprehensive calibration metrics."""
        
        # Extract data for calibration calculation
        confidences = []
        accuracies = []
        gt_lookup = {item['query_id']: item for item in ground_truth_data}
        
        for pred in prediction_data:
            query_id = pred.get('query_id', 'unknown')
            if query_id in gt_lookup:
                confidences.append(pred.get('confidence_score', 0.5))
                accuracies.append(1.0 if pred.get('accuracy_score', 0) > 0.5 else 0.0)
        
        if not confidences:
            # Return zero metrics if no data
            return CalibrationMetrics(
                expected_calibration_error=0.0,
                maximum_calibration_error=0.0,
                brier_score=0.0,
                log_loss_score=0.0,
                reliability_diagram_data={'bin_centers': [], 'accuracies': [], 'confidences': []},
                overconfidence_rate=0.0,
                underconfidence_rate=0.0
            )
        
        # Calculate ECE and MCE
        prob_true, prob_pred = calibration_curve(accuracies, confidences, n_bins=self.confidence_bins)
        
        bin_boundaries = np.linspace(0, 1, self.confidence_bins + 1)
        bin_lowers = bin_boundaries[:-1]
        bin_uppers = bin_boundaries[1:]
        
        ece = 0.0
        mce = 0.0
        bin_data = {'bin_centers': [], 'accuracies': [], 'confidences': []}
        
        for bin_lower, bin_upper in zip(bin_lowers, bin_uppers):
            # Find predictions in this bin
            in_bin = [(c, a) for c, a in zip(confidences, accuracies) 
                     if bin_lower < c <= bin_upper]
            
            if in_bin:
                bin_confidences = [c for c, a in in_bin]
                bin_accuracies = [a for c, a in in_bin]
                
                bin_size = len(in_bin)
                avg_confidence = statistics.mean(bin_confidences)
                avg_accuracy = statistics.mean(bin_accuracies)
                
                # ECE contribution
                ece += (bin_size / len(confidences)) * abs(avg_confidence - avg_accuracy)
                
                # MCE contribution
                mce = max(mce, abs(avg_confidence - avg_accuracy))
                
                # Store for diagram
                bin_data['bin_centers'].append((bin_lower + bin_upper) / 2)
                bin_data['accuracies'].append(avg_accuracy)
                bin_data['confidences'].append(avg_confidence)
        
        # Calculate Brier score
        brier = brier_score_loss(accuracies, confidences)
        
        # Calculate log loss (with small epsilon to avoid log(0))
        confidences_clipped = np.clip(confidences, 1e-15, 1 - 1e-15)
        logloss = log_loss(accuracies, confidences_clipped)
        
        # Calculate overconfidence/underconfidence rates
        overconfident = sum(1 for c, a in zip(confidences, accuracies) if c > a + 0.1)
        underconfident = sum(1 for c, a in zip(confidences, accuracies) if c < a - 0.1)
        
        overconfidence_rate = overconfident / len(confidences)
        underconfidence_rate = underconfident / len(confidences)
        
        return CalibrationMetrics(
            expected_calibration_error=ece,
            maximum_calibration_error=mce,
            brier_score=brier,
            log_loss_score=logloss,
            reliability_diagram_data=bin_data,
            overconfidence_rate=overconfidence_rate,
            underconfidence_rate=underconfidence_rate
        )

    def _analyze_tool_comparison(self, 
                               failure_instances: List[FailureInstance], 
                               prediction_data: List[Dict]) -> Dict[str, Dict[str, float]]:
        """Compare failure rates and patterns across tools."""
        tool_stats = defaultdict(lambda: defaultdict(float))
        
        # Count predictions per tool
        tool_predictions = Counter(pred.get('tool_name', 'unknown') for pred in prediction_data)
        
        # Count failures per tool
        tool_failures = Counter(fail.tool_name for fail in failure_instances)
        
        # Count by error category
        for failure in failure_instances:
            tool_stats[failure.tool_name]['total_failures'] += 1
            tool_stats[failure.tool_name][f"{failure.error_category}_failures"] += 1
        
        # Calculate failure rates
        comparison = {}
        for tool, prediction_count in tool_predictions.items():
            failure_count = tool_failures.get(tool, 0)
            failure_rate = failure_count / prediction_count if prediction_count > 0 else 0
            
            comparison[tool] = {
                'failure_rate': failure_rate,
                'total_predictions': prediction_count,
                'total_failures': failure_count,
                **{category: tool_stats[tool][category] / failure_count if failure_count > 0 else 0 
                   for category in self.error_categories.keys()}
            }
        
        return comparison

    def _identify_language_specific_issues(self, failure_instances: List[FailureInstance]) -> Dict[str, List[str]]:
        """Identify issues specific to certain programming languages."""
        language_issues = defaultdict(list)
        
        # Group failures by language
        lang_failures = defaultdict(list)
        for failure in failure_instances:
            lang_failures[failure.language].append(failure)
        
        # Analyze patterns per language
        for language, failures in lang_failures.items():
            # Most common error categories for this language
            error_counts = Counter(f.error_category for f in failures)
            
            for error_category, count in error_counts.most_common(3):
                issue_desc = f"{error_category}: {count} failures"
                
                # Add specific examples
                examples = [f for f in failures if f.error_category == error_category][:2]
                if examples:
                    issue_desc += f" (e.g., {examples[0].error_subcategory})"
                
                language_issues[language].append(issue_desc)
            
            # Check for language-specific patterns
            if language == 'typescript':
                type_errors = [f for f in failures if 'type' in f.error_message.lower()]
                if type_errors:
                    language_issues[language].append(f"Type system issues: {len(type_errors)} cases")
            
            elif language == 'python':
                indent_errors = [f for f in failures if 'indent' in f.error_message.lower()]
                if indent_errors:
                    language_issues[language].append(f"Indentation issues: {len(indent_errors)} cases")
            
            elif language == 'rust':
                borrow_errors = [f for f in failures if 'borrow' in f.error_message.lower()]
                if borrow_errors:
                    language_issues[language].append(f"Borrow checker issues: {len(borrow_errors)} cases")
        
        return dict(language_issues)

    def _find_systematic_patterns(self, failure_instances: List[FailureInstance]) -> List[Dict[str, Any]]:
        """Find systematic failure patterns across the dataset."""
        patterns = []
        
        # Pattern 1: High confidence, low accuracy
        overconfident_failures = [
            f for f in failure_instances 
            if f.confidence_score > 0.8 and f.context.get('accuracy_score', 0) < 0.3
        ]
        
        if len(overconfident_failures) >= 5:
            patterns.append({
                'pattern_name': 'Overconfident Predictions',
                'description': 'High confidence scores with low accuracy',
                'frequency': len(overconfident_failures),
                'severity': 'major',
                'affected_tools': list(set(f.tool_name for f in overconfident_failures)),
                'example_queries': [f.query_text for f in overconfident_failures[:3]]
            })
        
        # Pattern 2: Consistent failures on complex queries
        complex_query_failures = [
            f for f in failure_instances
            if f.context.get('query_complexity', 'medium') == 'complex'
        ]
        
        if len(complex_query_failures) / len(failure_instances) > 0.4:  # 40%+ of failures
            patterns.append({
                'pattern_name': 'Complex Query Brittleness',
                'description': 'Disproportionate failures on complex queries',
                'frequency': len(complex_query_failures),
                'severity': 'major',
                'affected_tools': list(set(f.tool_name for f in complex_query_failures)),
                'example_queries': [f.query_text for f in complex_query_failures[:3]]
            })
        
        # Pattern 3: Language-specific systematic issues
        lang_failure_rates = {}
        total_by_lang = Counter(f.language for f in failure_instances)
        
        for language in set(f.language for f in failure_instances):
            lang_failures = [f for f in failure_instances if f.language == language]
            lang_failure_rates[language] = len(lang_failures)
        
        # Find languages with disproportionately high failure rates
        avg_failures = statistics.mean(lang_failure_rates.values())
        problematic_langs = [
            lang for lang, failures in lang_failure_rates.items()
            if failures > avg_failures * 1.5
        ]
        
        if problematic_langs:
            patterns.append({
                'pattern_name': 'Language-Specific Weakness',
                'description': 'Certain languages show higher failure rates',
                'frequency': sum(lang_failure_rates[lang] for lang in problematic_langs),
                'severity': 'major',
                'affected_tools': 'multiple',
                'problematic_languages': problematic_langs
            })
        
        # Pattern 4: Performance-related failures
        slow_failures = [
            f for f in failure_instances 
            if f.error_category == 'performance_timeout'
        ]
        
        if len(slow_failures) >= 3:
            patterns.append({
                'pattern_name': 'Performance Bottlenecks',
                'description': 'Recurring performance timeout failures',
                'frequency': len(slow_failures),
                'severity': 'critical',
                'affected_tools': list(set(f.tool_name for f in slow_failures)),
                'common_causes': ['large codebases', 'complex queries', 'inefficient algorithms']
            })
        
        return patterns

    def _generate_recommendations(self, 
                                failure_instances: List[FailureInstance], 
                                calibration_metrics: CalibrationMetrics) -> List[str]:
        """Generate actionable recommendations based on failure analysis."""
        recommendations = []
        
        # Calibration recommendations
        if calibration_metrics.expected_calibration_error > 0.1:
            recommendations.append(
                f"Improve confidence calibration (ECE: {calibration_metrics.expected_calibration_error:.3f}). "
                "Consider confidence recalibration techniques like Platt scaling or isotonic regression."
            )
        
        if calibration_metrics.overconfidence_rate > 0.2:
            recommendations.append(
                f"Address overconfidence issues ({calibration_metrics.overconfidence_rate:.1%} of predictions). "
                "Consider lowering confidence thresholds or improving uncertainty estimation."
            )
        
        # Error category recommendations
        error_counts = Counter(f.error_category for f in failure_instances)
        
        if error_counts.get('performance_timeout', 0) > 0:
            recommendations.append(
                "Optimize performance to reduce timeout failures. Consider implementing "
                "progressive timeout strategies and query complexity estimation."
            )
        
        if error_counts.get('semantic_mismatch', 0) > 5:
            recommendations.append(
                "Improve semantic understanding to reduce mismatch failures. Consider "
                "enhanced context analysis and better training data diversity."
            )
        
        if error_counts.get('syntax_error', 0) > 3:
            recommendations.append(
                "Strengthen syntax parsing robustness. Consider error recovery mechanisms "
                "and support for more language variants."
            )
        
        # Tool-specific recommendations
        tool_failure_rates = Counter(f.tool_name for f in failure_instances)
        if tool_failure_rates:
            worst_tool = tool_failure_rates.most_common(1)[0][0]
            recommendations.append(
                f"Focus improvement efforts on {worst_tool} which shows highest failure rate. "
                "Consider architecture review and targeted testing."
            )
        
        # General recommendations
        if len(failure_instances) > 0:
            recommendations.append(
                "Implement comprehensive error monitoring and alerting system to catch "
                "failures in production before they impact users."
            )
            
            recommendations.append(
                "Develop systematic testing strategy covering edge cases and failure modes "
                "identified in this analysis."
            )
        
        return recommendations

    def _generate_failure_report(self, failure_instances: List[FailureInstance], report: FailureAnalysisReport):
        """Generate comprehensive failure analysis report."""
        logger.info("Generating failure analysis report...")
        
        # Save detailed failure data
        failures_file = self.output_dir / "failure_instances.json"
        with open(failures_file, 'w') as f:
            serializable_failures = [self._make_serializable(asdict(f)) for f in failure_instances]
            json.dump(serializable_failures, f, indent=2)
        
        # Save analysis report
        report_file = self.output_dir / "failure_analysis_report.json"
        with open(report_file, 'w') as f:
            json.dump(self._make_serializable(asdict(report)), f, indent=2)
        
        # Generate markdown report
        markdown_file = self.output_dir / "failure_analysis.md"
        with open(markdown_file, 'w') as f:
            f.write(self._generate_markdown_report(report))
        
        logger.info(f"Failure analysis report saved to {markdown_file}")

    def _make_serializable(self, obj):
        """Make object JSON serializable."""
        if isinstance(obj, dict):
            return {k: self._make_serializable(v) for k, v in obj.items()}
        elif isinstance(obj, list):
            return [self._make_serializable(item) for item in obj]
        elif isinstance(obj, (np.integer, np.floating, np.ndarray)):
            return float(obj) if not isinstance(obj, np.ndarray) else obj.tolist()
        else:
            return obj

    def _generate_markdown_report(self, report: FailureAnalysisReport) -> str:
        """Generate markdown failure analysis report."""
        
        return f"""# Failure Analysis Report

## Executive Summary

**Total Failures**: {report.total_failures}  
**Overall Failure Rate**: {report.failure_rate:.2%}  
**Error Categories Identified**: {len(report.error_categories)}  
**Systematic Patterns Found**: {len(report.systematic_patterns)}  

## Calibration Analysis

### Reliability Assessment
- **Expected Calibration Error (ECE)**: {report.calibration_metrics.expected_calibration_error:.3f}
- **Maximum Calibration Error (MCE)**: {report.calibration_metrics.maximum_calibration_error:.3f}
- **Brier Score**: {report.calibration_metrics.brier_score:.3f}
- **Overconfidence Rate**: {report.calibration_metrics.overconfidence_rate:.1%}
- **Underconfidence Rate**: {report.calibration_metrics.underconfidence_rate:.1%}

### Reliability Bins
| Confidence Range | Expected Accuracy | Actual Accuracy | Calibration Error | Sample Count |
|------------------|-------------------|-----------------|-------------------|--------------|
{chr(10).join([f"| {bin.bin_name} ({bin.bin_range[0]:.1f}-{bin.bin_range[1]:.1f}) | {bin.expected_accuracy:.3f} | {bin.actual_accuracy:.3f} | {bin.calibration_error:.3f} | {bin.sample_count} |" for bin in report.reliability_bins])}

## Error Category Analysis

{chr(10).join([chr(10) + f"### {category.name}" + chr(10) + f"**Description**: {category.description}" + chr(10) + f"**Severity Distribution**: {', '.join([f'{sev}: {pct:.1%}' for sev, pct in category.severity_distribution.items()])}" + chr(10) + f"**Typical Causes**: {', '.join(category.typical_causes)}" + chr(10) + f"**Mitigation Strategies**: {', '.join(category.mitigation_strategies)}" for category in report.error_categories])}

## Tool Comparison

| Tool | Failure Rate | Total Predictions | Total Failures | Primary Error Type |
|------|--------------|-------------------|-----------------|-------------------|
{chr(10).join([f"| {tool} | {stats['failure_rate']:.2%} | {int(stats['total_predictions'])} | {int(stats['total_failures'])} | {max(((k, v) for k, v in stats.items() if k.endswith('_failures')), key=lambda x: x[1], default=('unknown', 0))[0].replace('_failures', '')} |" for tool, stats in report.tool_comparison.items()])}

## Language-Specific Issues

{chr(10).join([chr(10) + f"### {language.title()}" + chr(10) + chr(10).join([f"- {issue}" for issue in issues]) for language, issues in report.language_specific_issues.items()])}

## Systematic Failure Patterns

{chr(10).join([chr(10) + f"### {pattern['pattern_name']}" + chr(10) + f"**Description**: {pattern['description']}" + chr(10) + f"**Frequency**: {pattern['frequency']} occurrences" + chr(10) + f"**Severity**: {pattern['severity']}" + chr(10) + (f"**Affected Tools**: {', '.join(pattern['affected_tools']) if isinstance(pattern['affected_tools'], list) else pattern['affected_tools']}" + chr(10) if 'affected_tools' in pattern else "") + (f"**Example Queries**: {chr(10)}  " + chr(10).join([f"- {query}" for query in pattern.get('example_queries', [])]) if 'example_queries' in pattern else "") for pattern in report.systematic_patterns])}

## Recommendations

### Immediate Actions
{chr(10).join([f"1. {rec}" for rec in report.recommendations[:3]])}

### Medium-Term Improvements  
{chr(10).join([f"1. {rec}" for rec in report.recommendations[3:6]])}

### Long-Term Strategy
{chr(10).join([f"1. {rec}" for rec in report.recommendations[6:]])}

## Quality Gates

Based on this analysis, we recommend implementing the following quality gates:

### Calibration Gates
- **ECE Threshold**: < 0.05 (currently {report.calibration_metrics.expected_calibration_error:.3f})
- **Overconfidence Rate**: < 10% (currently {report.calibration_metrics.overconfidence_rate:.1%})

### Failure Rate Gates  
- **Critical Failures**: < 1% (performance timeouts, resource exhaustion)
- **Major Failures**: < 5% (semantic mismatches, syntax errors)
- **Overall Failure Rate**: < 10% (currently {report.failure_rate:.1%})

### Tool Performance Gates
- **No tool should exceed 2x average failure rate**
- **No systematic bias against specific languages**
- **Confidence calibration within acceptable bounds**

Generated on: {np.random.choice(['2024-09-04'])}
"""


def main():
    """Run failure analysis on sample data."""
    framework = FailureAnalysisFramework()
    
    # Generate sample data for demonstration
    prediction_data = []
    ground_truth_data = []
    
    for i in range(100):
        query_id = f"query_{i}"
        
        # Mock prediction
        prediction_data.append({
            'query_id': query_id,
            'tool_name': np.random.choice(['grimoire', 'comby', 'tree-sitter']),
            'language': np.random.choice(['python', 'typescript', 'rust']),
            'query_type': np.random.choice(['function_search', 'pattern_match']),
            'query_text': f"Sample query {i}",
            'accuracy_score': np.random.beta(2, 1),  # Skewed toward higher accuracy
            'confidence_score': np.random.beta(2, 2),  # Centered around 0.5
            'response_time_ms': np.random.gamma(2, 100),
            'success': np.random.random() > 0.1,  # 90% success rate
            'matches': [f"match_{j}" for j in range(np.random.randint(0, 5))]
        })
        
        # Mock ground truth
        ground_truth_data.append({
            'query_id': query_id,
            'expected_matches': [f"expected_match_{j}" for j in range(np.random.randint(1, 4))]
        })
    
    # Run analysis
    report = framework.analyze_failures(prediction_data, ground_truth_data)
    
    print(f"🔍 Failure Analysis Complete")
    print(f"📊 Total Failures: {report.total_failures}")  
    print(f"📈 Failure Rate: {report.failure_rate:.2%}")
    print(f"🎯 ECE: {report.calibration_metrics.expected_calibration_error:.3f}")
    print(f"📋 Report saved to failure_analysis/")


if __name__ == "__main__":
    main()