#!/usr/bin/env python3
"""
Validate Quick Reproduction Results

Validates that the quick reproduction results match the expected paper results
within acceptable tolerances. This ensures the reproducibility package works correctly.
"""

import argparse
import json
import logging
import sys
from pathlib import Path
from typing import Dict, Any, List, Tuple
import numpy as np

# Setup logging
logging.basicConfig(level=logging.INFO, format='%(asctime)s - %(levelname)s - %(message)s')
logger = logging.getLogger(__name__)

# Expected results from the paper
EXPECTED_RESULTS = {
    'performance_comparison': {
        'grimoire': {
            'recall_at_10': {'mean': 0.8479, 'std': 0.0507, 'tolerance': 0.02},
            'exact_apply_rate': {'mean': 0.786, 'std': 0.041, 'tolerance': 0.02},
            'damage_rate': {'mean': 0.127, 'std': 0.024, 'tolerance': 0.01},
            'p95_latency_ms': {'mean': 111.2, 'tolerance': 10.0},
            'failure_rate': {'mean': 0.070, 'tolerance': 0.01}
        },
        'tree_sitter': {
            'recall_at_10': {'mean': 0.717, 'tolerance': 0.02},
            'exact_apply_rate': {'mean': 0.673, 'tolerance': 0.02},
            'damage_rate': {'mean': 0.197, 'tolerance': 0.01}
        },
        'ripgrep': {
            'recall_at_10': {'mean': 0.642, 'tolerance': 0.02},
            'exact_apply_rate': {'mean': 0.591, 'tolerance': 0.02},
            'damage_rate': {'mean': 0.284, 'tolerance': 0.02}
        },
        'comby': {
            'recall_at_10': {'mean': 0.583, 'tolerance': 0.02},
            'exact_apply_rate': {'mean': 0.542, 'tolerance': 0.02},
            'damage_rate': {'mean': 0.318, 'tolerance': 0.02}
        }
    },
    'ablation_study': {
        'full_system': {
            'recall_at_10': {'mean': 0.8479, 'tolerance': 0.01}
        },
        'no_semantic_analysis': {
            'recall_at_10': {'mean': 0.6729, 'tolerance': 0.02}
        },
        'no_fuzzy_matching': {
            'recall_at_10': {'mean': 0.7341, 'tolerance': 0.02}
        },
        'no_ast_parsing': {
            'recall_at_10': {'mean': 0.6124, 'tolerance': 0.02}
        }
    },
    'statistical_significance': {
        'anova_f_statistic': {'min_value': 1800, 'description': 'F-statistic should be > 1800'},
        'p_value': {'max_value': 0.001, 'description': 'p-value should be < 0.001'},
        'effect_sizes': {'min_value': 1.0, 'description': 'Effect sizes should be > 1.0 (large effect)'}
    }
}

# Required output files for quick reproduction
REQUIRED_FILES = [
    'table1_performance_comparison.tex',
    'table2_ablation_study.tex',
    'figure3_latency_analysis.png',
    'performance_comparison_data.json',
    'ablation_study_data.json'
]

def validate_file_exists(results_dir: Path, filename: str) -> bool:
    """Check if a required file exists."""
    file_path = results_dir / filename
    if not file_path.exists():
        logger.error(f"❌ Missing required file: {filename}")
        return False
    
    logger.debug(f"✅ Found file: {filename}")
    return True

def validate_latex_table(file_path: Path, table_type: str) -> bool:
    """Validate LaTeX table format and content."""
    try:
        with open(file_path, 'r') as f:
            content = f.read()
        
        # Check for basic LaTeX table structure
        required_elements = [
            r'\begin{table*}',
            r'\end{table*}',
            r'\begin{tabular}',
            r'\end{tabular}',
            r'\toprule',
            r'\bottomrule',
            r'\caption{'
        ]
        
        for element in required_elements:
            if element not in content:
                logger.error(f"❌ Missing LaTeX element in {file_path.name}: {element}")
                return False
        
        # Check for specific content based on table type
        if table_type == 'performance_comparison':
            expected_content = ['Grimoire', 'Tree-sitter', 'ripgrep', 'Comby', 'Recall@10']
        elif table_type == 'ablation_study':
            expected_content = ['Grimoire (Full)', 'Semantic Analysis', 'Fuzzy Matching', 'AST Parsing']
        else:
            expected_content = []
        
        for content_item in expected_content:
            if content_item not in content:
                logger.warning(f"⚠️  Expected content not found in {file_path.name}: {content_item}")
        
        logger.debug(f"✅ LaTeX table validated: {file_path.name}")
        return True
        
    except Exception as e:
        logger.error(f"❌ Error validating LaTeX table {file_path}: {e}")
        return False

def validate_json_data(file_path: Path, data_type: str) -> Tuple[bool, Dict[str, Any]]:
    """Validate JSON data file structure and content."""
    try:
        with open(file_path, 'r') as f:
            data = json.load(f)
        
        if data_type == 'performance_comparison':
            # Validate structure
            if 'results' not in data:
                logger.error(f"❌ Missing 'results' key in {file_path.name}")
                return False, {}
            
            # Check for required tools
            results = data['results']
            required_tools = ['grimoire', 'tree_sitter', 'ripgrep', 'comby']
            for tool in required_tools:
                if tool not in results:
                    logger.error(f"❌ Missing tool in results: {tool}")
                    return False, {}
            
            # Check for required metrics
            for tool in required_tools:
                required_metrics = ['recall_at_10', 'exact_apply_rate', 'damage_rate']
                for metric in required_metrics:
                    if metric not in results[tool]:
                        logger.error(f"❌ Missing metric {metric} for tool {tool}")
                        return False, {}
        
        elif data_type == 'ablation_study':
            if 'ablation_results' not in data:
                logger.error(f"❌ Missing 'ablation_results' key in {file_path.name}")
                return False, {}
            
            # Check for required configurations
            ablation_results = data['ablation_results']
            required_configs = ['full_system', 'no_semantic_analysis', 'no_fuzzy_matching', 'no_ast_parsing']
            for config in required_configs:
                if config not in ablation_results:
                    logger.error(f"❌ Missing ablation configuration: {config}")
                    return False, {}
        
        logger.debug(f"✅ JSON data structure validated: {file_path.name}")
        return True, data
        
    except json.JSONDecodeError as e:
        logger.error(f"❌ Invalid JSON in {file_path}: {e}")
        return False, {}
    except Exception as e:
        logger.error(f"❌ Error validating JSON data {file_path}: {e}")
        return False, {}

def validate_numerical_results(data: Dict[str, Any], expected: Dict[str, Any], category: str) -> bool:
    """Validate numerical results against expected values."""
    validation_passed = True
    
    if category == 'performance_comparison':
        results = data.get('results', {})
        expected_results = expected.get('performance_comparison', {})
        
        for tool, tool_expected in expected_results.items():
            if tool not in results:
                logger.error(f"❌ Tool missing from results: {tool}")
                validation_passed = False
                continue
            
            tool_results = results[tool]
            
            for metric, expected_values in tool_expected.items():
                if metric not in tool_results:
                    logger.warning(f"⚠️  Metric missing from {tool}: {metric}")
                    continue
                
                actual_mean = tool_results[metric].get('mean', 0)
                expected_mean = expected_values['mean']
                tolerance = expected_values.get('tolerance', 0.02)
                
                diff = abs(actual_mean - expected_mean)
                
                if diff > tolerance:
                    logger.error(f"❌ Validation failed: {tool}.{metric}")
                    logger.error(f"   Expected: {expected_mean:.4f} ± {tolerance:.4f}")
                    logger.error(f"   Actual: {actual_mean:.4f}")
                    logger.error(f"   Difference: {diff:.4f}")
                    validation_passed = False
                else:
                    logger.debug(f"✅ Validation passed: {tool}.{metric} (diff: {diff:.4f})")
    
    elif category == 'ablation_study':
        ablation_results = data.get('ablation_results', {})
        expected_results = expected.get('ablation_study', {})
        
        for config, config_expected in expected_results.items():
            if config not in ablation_results:
                logger.error(f"❌ Configuration missing from ablation results: {config}")
                validation_passed = False
                continue
            
            config_results = ablation_results[config]
            
            for metric, expected_values in config_expected.items():
                if metric not in config_results:
                    logger.warning(f"⚠️  Metric missing from {config}: {metric}")
                    continue
                
                actual_mean = config_results[metric].get('mean', 0)
                expected_mean = expected_values['mean']
                tolerance = expected_values.get('tolerance', 0.02)
                
                diff = abs(actual_mean - expected_mean)
                
                if diff > tolerance:
                    logger.error(f"❌ Ablation validation failed: {config}.{metric}")
                    logger.error(f"   Expected: {expected_mean:.4f} ± {tolerance:.4f}")
                    logger.error(f"   Actual: {actual_mean:.4f}")
                    logger.error(f"   Difference: {diff:.4f}")
                    validation_passed = False
                else:
                    logger.debug(f"✅ Ablation validation passed: {config}.{metric} (diff: {diff:.4f})")
    
    return validation_passed

def validate_statistical_analysis(data: Dict[str, Any]) -> bool:
    """Validate statistical analysis results."""
    validation_passed = True
    
    # Check performance comparison statistical analysis
    if 'statistical_analysis' in data:
        stats_data = data['statistical_analysis']
        expected_stats = EXPECTED_RESULTS['statistical_significance']
        
        # Validate ANOVA results
        for metric in ['recall_at_10', 'exact_apply_rate', 'damage_rate']:
            if metric in stats_data:
                metric_stats = stats_data[metric]
                
                # Check F-statistic
                if 'f_statistic' in metric_stats:
                    f_stat = metric_stats['f_statistic']
                    if f_stat < expected_stats['anova_f_statistic']['min_value']:
                        logger.warning(f"⚠️  Low F-statistic for {metric}: {f_stat}")
                    else:
                        logger.debug(f"✅ F-statistic validated for {metric}: {f_stat}")
                
                # Check p-value
                if 'p_value' in metric_stats:
                    p_value = metric_stats['p_value']
                    if p_value > expected_stats['p_value']['max_value']:
                        logger.error(f"❌ High p-value for {metric}: {p_value}")
                        validation_passed = False
                    else:
                        logger.debug(f"✅ p-value validated for {metric}: {p_value}")
                
                # Check effect sizes
                if 'effect_sizes' in metric_stats:
                    effect_sizes = metric_stats['effect_sizes']
                    for comparison, effect_size in effect_sizes.items():
                        if abs(effect_size) < expected_stats['effect_sizes']['min_value']:
                            logger.warning(f"⚠️  Small effect size for {comparison}: {effect_size}")
                        else:
                            logger.debug(f"✅ Effect size validated for {comparison}: {effect_size}")
    
    return validation_passed

def validate_image_file(file_path: Path) -> bool:
    """Basic validation of image file."""
    try:
        # Check file size (should be reasonable for a figure)
        file_size = file_path.stat().st_size
        if file_size < 1000:  # Less than 1KB is probably empty
            logger.error(f"❌ Image file too small: {file_path.name} ({file_size} bytes)")
            return False
        elif file_size > 10 * 1024 * 1024:  # More than 10MB is probably too large
            logger.warning(f"⚠️  Large image file: {file_path.name} ({file_size / 1024 / 1024:.1f} MB)")
        
        # Check file extension
        if file_path.suffix.lower() not in ['.png', '.jpg', '.jpeg', '.pdf', '.svg']:
            logger.warning(f"⚠️  Unexpected image format: {file_path.name}")
        
        logger.debug(f"✅ Image file validated: {file_path.name}")
        return True
        
    except Exception as e:
        logger.error(f"❌ Error validating image file {file_path}: {e}")
        return False

def main():
    parser = argparse.ArgumentParser(description='Validate quick reproduction results')
    parser.add_argument('results_dir', type=str, help='Directory containing reproduction results')
    parser.add_argument('--strict', action='store_true', 
                       help='Use strict validation (fail on warnings)')
    parser.add_argument('--verbose', action='store_true',
                       help='Enable verbose output')
    
    args = parser.parse_args()
    
    if args.verbose:
        logger.setLevel(logging.DEBUG)
    
    results_dir = Path(args.results_dir)
    
    if not results_dir.exists():
        logger.error(f"❌ Results directory does not exist: {results_dir}")
        sys.exit(1)
    
    logger.info(f"🔍 Validating quick reproduction results in: {results_dir}")
    
    validation_passed = True
    warnings_count = 0
    
    # 1. Check required files exist
    logger.info("1. Checking required files...")
    for filename in REQUIRED_FILES:
        if not validate_file_exists(results_dir, filename):
            validation_passed = False
    
    # 2. Validate LaTeX tables
    logger.info("2. Validating LaTeX tables...")
    latex_files = [
        ('table1_performance_comparison.tex', 'performance_comparison'),
        ('table2_ablation_study.tex', 'ablation_study')
    ]
    
    for filename, table_type in latex_files:
        file_path = results_dir / filename
        if file_path.exists():
            if not validate_latex_table(file_path, table_type):
                validation_passed = False
    
    # 3. Validate JSON data
    logger.info("3. Validating JSON data...")
    json_files = [
        ('performance_comparison_data.json', 'performance_comparison'),
        ('ablation_study_data.json', 'ablation_study')
    ]
    
    for filename, data_type in json_files:
        file_path = results_dir / filename
        if file_path.exists():
            is_valid, data = validate_json_data(file_path, data_type)
            if not is_valid:
                validation_passed = False
            else:
                # Validate numerical results
                if not validate_numerical_results(data, EXPECTED_RESULTS, data_type):
                    validation_passed = False
                
                # Validate statistical analysis (for performance comparison)
                if data_type == 'performance_comparison':
                    if not validate_statistical_analysis(data):
                        validation_passed = False
    
    # 4. Validate image files
    logger.info("4. Validating image files...")
    image_files = ['figure3_latency_analysis.png']
    
    for filename in image_files:
        file_path = results_dir / filename
        if file_path.exists():
            if not validate_image_file(file_path):
                if args.strict:
                    validation_passed = False
                else:
                    warnings_count += 1
    
    # 5. Summary
    logger.info("=" * 60)
    if validation_passed:
        if warnings_count > 0:
            logger.info(f"✅ Validation passed with {warnings_count} warnings")
        else:
            logger.info("✅ All validations passed successfully")
        logger.info("🎯 Quick reproduction results are valid and match paper expectations")
        sys.exit(0)
    else:
        logger.error("❌ Validation failed")
        logger.error("🚨 Quick reproduction results do not match paper expectations")
        sys.exit(1)

if __name__ == '__main__':
    main()